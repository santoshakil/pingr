# ADR-001: Architecture

## Context
Building a minimal, cross-platform ping library for Flutter FFI with emphasis on:
- Binary size (<100KB total)
- Platform support (iOS, Android, macOS, Linux, Windows)
- Correctness (proper ICMPv4/v6, checksums, timing)
- Android compatibility (fallback when ICMP blocked)

## Decision

### Layered Architecture

```
┌─────────────────────────────────────────┐
│         Flutter Plugin (Dart)           │
│    clients/flutter/ping/lib/ping.dart   │
└─────────────────┬───────────────────────┘
                  │ FFI (C ABI)
┌─────────────────▼───────────────────────┐
│         pingr_ffi (cdylib/staticlib)     │
│    - Session management                 │
│    - Event polling                      │
│    - Thread safety                      │
└─────────────────┬───────────────────────┘
                  │ Rust API
┌─────────────────▼───────────────────────┐
│         pingr_os (std backends)          │
│    - Unix: SOCK_DGRAM ICMP              │
│    - Windows: IcmpSendEcho2/6           │
│    - Fallback: TCP/UDP latency          │
└─────────────────┬───────────────────────┘
                  │ Traits
┌─────────────────▼───────────────────────┐
│         pingr_core (no_std)              │
│    - ICMP encode/decode                 │
│    - Checksums                          │
│    - State machine                      │
│    - Stats                              │
└─────────────────────────────────────────┘
```

### pingr_core (no_std)

**Purpose**: Platform-agnostic ICMP logic

**Features**:
- `icmpv4` (default): ICMPv4 Echo Request/Reply
- `icmpv6` (default): ICMPv6 Echo Request/Reply with pseudo-header
- `stats` (default): RTT, jitter, loss, percentiles
- `control-ttl`: TTL/HopLimit parsing
- `alloc`: Multi-probe tracking
- `std`: Enable std (implies alloc)

**Traits**:
```rust
trait Clock {
    fn now_micros() -> u64; // monotonic
}

trait Rng {
    fn next_u16() -> u16;
}

trait PacketBuf {
    fn as_bytes(&self) -> &[u8];
    fn as_bytes_mut(&mut self) -> &mut [u8];
}

trait ProbeDriver {
    fn send(&mut self, data: &[u8]) -> Result<()>;
    fn recv(&mut self, buf: &mut [u8]) -> Result<(usize, RecvMeta)>;
}
```

**Core Types**:
```rust
struct Icmpv4Packet { /* 8-byte header + payload */ }
struct Icmpv6Packet { /* 8-byte header + payload */ }

struct Stats {
    sent: u32,
    recv: u32,
    rtt_min_us: u32,
    rtt_max_us: u32,
    rtt_avg_us: u32,
    rtt_p50_us: u32,
    rtt_p95_us: u32,
    rtt_p99_us: u32,
    jitter_us: u32,
}

enum ProbeState {
    Idle,
    Sent { seq: u16, sent_at_us: u64 },
    Replied { seq: u16, rtt_us: u32, ttl: u8 },
    Timeout { seq: u16 },
}
```

**Zero Panic**: All parsing bounds-checked, no `.unwrap()` or `.expect()`

### pingr_os (std backends)

**Purpose**: Platform-specific socket/API implementations

**Backends**:

1. **backend-unix-sys** (Linux, macOS, iOS, Unix)
   - `SOCK_DGRAM` + `IPPROTO_ICMP` / `IPPROTO_ICMPV6`
   - Ancillary control: `IP_RECVTTL`, `IPV6_RECVHOPLIMIT`
   - Zero-copy `recvmsg` with `msghdr`
   - Unprivileged on Linux 3.0+ with `net.ipv4.ping_group_range`

2. **backend-windows-icmp** (Windows)
   - `IcmpSendEcho2` (v4) / `Icmp6SendEcho2` (v6)
   - Overlapped I/O for async
   - Reuse `HANDLE` and reply buffers
   - Map Win32 errors to our `Error` enum

3. **backend-fallback** (Android, restricted environments)
   - TCP `connect()` to port 443 (configurable)
   - UDP `connect()` + RTT estimation
   - Same `Stats` output with `mode` field
   - Auto-selected when ICMP fails with `EPERM`

**Auto-Selection**:
```rust
pub fn create_prober(config: &Config) -> Result<Box<dyn ProbeDriver>> {
    #[cfg(unix)]
    match unix_sys::create_icmp_socket(config) {
        Ok(sock) => return Ok(Box::new(sock)),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
            // fallback
        }
        Err(e) => return Err(e),
    }

    #[cfg(windows)]
    return Ok(Box::new(windows_icmp::WindowsProber::new(config)?));

    // fallback
    Ok(Box::new(fallback::TcpProber::new(config)?))
}
```

### pingr_ffi (C ABI)

**Purpose**: Expose to Flutter via FFI

**API Design**:
```c
// Opaque handle
typedef struct PingSession PingSession;

// Config (repr(C))
typedef struct {
    uint8_t ip_version; // 4 or 6
    uint16_t timeout_ms;
    uint8_t ttl;
    uint16_t payload_size;
    uint32_t interval_ms;
} PingConfig;

// Event (repr(C))
typedef enum {
    EVENT_PROGRESS = 1,
    EVENT_SUMMARY = 2,
    EVENT_ERROR = 3,
} EventType;

typedef struct {
    EventType type;
    union {
        struct {
            uint16_t seq;
            uint32_t rtt_us;
            uint8_t ttl;
        } progress;
        struct {
            uint32_t sent;
            uint32_t recv;
            uint32_t rtt_min_us;
            uint32_t rtt_avg_us;
            uint32_t rtt_p95_us;
            uint32_t loss_percent;
        } summary;
        struct {
            uint32_t code;
            char message[128];
        } error;
    };
} PingEvent;

// API
PingSession* ping_create_session(const PingConfig* cfg);
int ping_start_probe(PingSession* s, const char* target, size_t len);
int ping_poll_next(PingSession* s, PingEvent* out);
void ping_stop_session(PingSession* s);
void ping_free(PingSession* s);
```

**Panic Safety**: All FFI entry points catch panics, return error codes

**Threading**: Internal thread pool for probe work, poll is non-blocking

### Platform Matrix

| Platform | ICMP v4 | ICMP v6 | Fallback | Notes |
|----------|---------|---------|----------|-------|
| Linux    | ✓ DGRAM | ✓ DGRAM | ✓ TCP/UDP | Unprivileged with sysctl |
| macOS    | ✓ DGRAM | ✓ DGRAM | ✓ TCP/UDP | Works out of box |
| iOS      | ✓ DGRAM | ✓ DGRAM | ✓ TCP/UDP | Needs entitlements |
| Windows  | ✓ IpHlp | ✓ IpHlp | ✓ TCP/UDP | IcmpSendEcho2 API |
| Android  | ⚠ DGRAM | ⚠ DGRAM | ✓ TCP/UDP | ICMP often blocked, auto-fallback |

## Consequences

**Positive**:
- Small binary (target <100KB)
- Works on Android without root
- Correct ICMPv6 implementation
- no_std core for future embedded use
- Panic-free FFI

**Negative**:
- More code to maintain vs using pnet
- Fallback mode not true ICMP
- Windows backend requires windows-sys dep

**Risks**:
- Android ICMP permissions vary by device/version
- iOS entitlements may be rejected by App Store (mitigated: TCP/UDP fallback)

## Size Estimate

| Crate | Estimated Size |
|-------|----------------|
| pingr_core | 15-20KB |
| pingr_os (unix) | 10-15KB |
| pingr_os (windows) | 20-30KB |
| pingr_ffi | 30-40KB |
| **Total** | **55-105KB** |

vs existing solutions: 1.5-4MB (15-40x reduction)