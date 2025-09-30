# Android ICMP and Fallback Strategy

## Problem

Android restricts ICMP Echo (ping) for user applications:

1. **SELinux Policies**: Block raw socket access
2. **Permissions**: `INTERNET` permission insufficient for ICMP
3. **Security**: Prevents user apps from ICMP flood attacks
4. **Versions**: Restrictions tightened in Android 10+

## ICMP on Android

### Raw Sockets (Blocked)
```rust
// This FAILS on Android with EPERM
socket(AF_INET, SOCK_RAW, IPPROTO_ICMP)
```
- Requires `CAP_NET_RAW` capability
- Not available to user apps
- Only system apps and root

### DGRAM Sockets (Blocked)
```rust
// This also FAILS on Android with EPERM
socket(AF_INET, SOCK_DGRAM, IPPROTO_ICMP)
```
- Works on Linux desktops (3.0+ with sysctl)
- Blocked by SELinux on Android
- Even with `/proc/sys/net/ipv4/ping_group_range`

### System Binary (Unreliable)
```rust
// NOT RECOMMENDED
std::process::Command::new("/system/bin/ping")
    .arg("-c 1")
    .arg(target)
    .output()
```
- **Issues**:
  - Path varies by device
  - Output format inconsistent
  - Requires parsing text output
  - Security: Command injection risk
  - Performance: Process spawn overhead
  - Permissions: May still require root
- **Verdict**: Unsuitable for library

## Solution: TCP/UDP Fallback

### TCP Connect Latency
```rust
let start = Instant::now();
TcpStream::connect_timeout(&addr, timeout)?;
let rtt = start.elapsed();
```
- **Pros**:
  - Works without special permissions
  - Accurate RTT for reachability
  - Measures actual connectivity
- **Cons**:
  - Port must be open (default: 443 HTTPS)
  - Not true ICMP
  - Connection overhead

### UDP Connect + RTT Estimation
```rust
let sock = UdpSocket::bind("0.0.0.0:0")?;
sock.connect(&addr)?;
let start = Instant::now();
sock.send(&[0u8; 1])?;
// Timeout or ICMP Port Unreachable = RTT
let rtt = start.elapsed();
```
- **Pros**:
  - Works without permissions
  - Faster than TCP (no handshake)
- **Cons**:
  - Less reliable than TCP
  - Depends on ICMP Port Unreachable
  - May be rate-limited

### Auto-Selection Logic
```rust
pub fn create_prober(config: &Config) -> Box<dyn ProbeDriver> {
    #[cfg(target_os = "android")]
    {
        // Try ICMP first
        if let Ok(icmp) = try_icmp_socket() {
            return Box::new(icmp);
        }
        // Auto-fallback to TCP
        return Box::new(TcpProber::new(config.fallback_port));
    }

    #[cfg(not(target_os = "android"))]
    {
        Box::new(IcmpProber::new(config))
    }
}
```

## Fallback Configuration

### Default Settings
- **Mode**: TCP connect
- **Port**: 443 (HTTPS)
- **Timeout**: Same as ICMP timeout
- **Result**: Same `Stats` struct with `mode` field

### User Configuration
```dart
PingConfig(
  fallbackMode: FallbackMode.tcp,
  fallbackPort: 443,
  // or
  fallbackMode: FallbackMode.udp,
  fallbackPort: 80,
)
```

## Behavior Matrix

| Scenario | Behavior |
|----------|----------|
| Android, ICMP allowed (rare) | Use ICMP |
| Android, ICMP denied (common) | Auto-fallback to TCP:443 |
| Android, custom port | TCP to user port |
| iOS/macOS/Linux/Windows | Use ICMP, TCP as user option |

## Result Differences

### ICMP Mode
```rust
PingEvent::Progress {
    seq: 1,
    rtt_us: 12345,
    ttl: 64,
    mode: ProbeMode::Icmpv4,
}
```

### TCP Fallback Mode
```rust
PingEvent::Progress {
    seq: 1,
    rtt_us: 23456,
    ttl: 0,  // N/A
    mode: ProbeMode::TcpFallback,
}
```

## Testing on Android

### Detect Mode
```dart
final result = await ping.probe('8.8.8.8');
if (result.mode == ProbeMode.tcpFallback) {
  print('Running in TCP fallback (ICMP blocked)');
}
```

### Verify Fallback
```bash
# Build for Android
cd clients/flutter/ping/example
flutter build apk --release

# Install and test
adb install build/app/outputs/flutter-apk/app-release.apk
adb logcat | grep -i ping
```

## Performance Considerations

| Method | RTT Overhead | Notes |
|--------|--------------|-------|
| ICMP | ~0ms | True RTT |
| TCP | +1-2 RTT | Handshake overhead |
| UDP | ~0ms | If unreachable reply received |

### TCP Overhead Explanation
TCP connect measures:
1. SYN → (RTT/2)
2. SYN-ACK ← (RTT/2)
3. ACK → (RTT/2 if measured)

Total: ~1.5-2x RTT vs ICMP

**Mitigation**: Document this in results; users understand trade-off

## Recommendations

1. **Default**: Auto-select with TCP:443 fallback
2. **Document**: Clearly state when fallback is used
3. **Expose**: `mode` field in results
4. **Configure**: Allow custom fallback port
5. **Test**: Verify on real Android devices (not emulator)

## References
- Android SELinux policies: `/sys/fs/selinux/policy`
- Linux ping_group_range: `/proc/sys/net/ipv4/ping_group_range`
- IANA Port 443: HTTPS (most likely to be open)
- RFC 792: ICMP (Echo Request/Reply)