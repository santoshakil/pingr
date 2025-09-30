# Rust Ping Crate Comparison

## Overview
Analysis of existing Rust ICMP ping implementations to identify gaps and optimization opportunities.

## Analyzed Crates

### 1. surge-ping (v0.8.x)
**Repository**: https://github.com/kolapapa/surge-ping

**Dependencies**:
- `pnet_packet` - Heavy packet parsing library (~800KB compiled)
- `tokio` - Async runtime (required)
- `parking_lot` - Mutex impl
- `socket2` - Socket wrapper
- `rand` - RNG
- `thiserror` - Error handling
- `hex` - Hex encoding
- `tracing` - Logging

**Positives**:
- Tokio-based async API
- Supports ICMPv4 and ICMPv6
- Good error handling
- Decent documentation

**Drawbacks**:
- **Size**: pnet_packet adds ~800KB+ to binary
- **Async-only**: Requires tokio runtime
- **No no_std**: Cannot use in embedded/bare-metal
- **No fallback**: No TCP/UDP fallback for restricted environments
- **Android**: ICMP often blocked, no alternative provided
- **Alloc patterns**: Creates new client per ping call in shortcut API
- **Platform gaps**: Windows support unclear
- **Dependencies**: 7+ runtime deps

### 2. fastping-rs (v0.2.x)
**Repository**: https://github.com/bparli/fastping-rs

**Dependencies**:
- `pnet` - Full libpnet stack (very heavy, 2MB+)
- `pnet_packet`
- `rand`

**Positives**:
- Simple API
- Multi-target support

**Drawbacks**:
- **Size**: Full libpnet is massive (2-3MB)
- **No no_std**: std-only
- **Limited features**: No TTL/hop limit control
- **ICMPv6**: Limited or no IPv6 support
- **No fallback**: ICMP-only
- **Platform**: Linux/macOS focused, Windows unclear
- **Unmaintained**: Last update 2+ years ago

### 3. ping (crate) / rust-ping
**Repository**: Various implementations exist

**Common Issues**:
- Name conflict on crates.io
- Most are wrappers around system `ping` binary (exec)
- **Android**: Executing /system/bin/ping has permission issues
- Not suitable for library use
- No programmatic control

### 4. tokio-icmp-echo
**Status**: Limited availability

**Drawbacks**:
- Tokio-dependent
- No widespread adoption
- Similar issues to surge-ping

## Common Patterns & Issues

### Size Issues
- **pnet_packet**: 800KB - 1MB added to binary
- **Full pnet**: 2-3MB added to binary
- **tokio**: 500KB+ if not already used
- Total overhead: 1.5MB - 4MB typical

### Platform Issues
- **Android**: ICMP often blocked by SELinux, no fallback
- **Windows**: Most use raw sockets, should use IcmpSendEcho2 API
- **iOS**: Works but needs entitlements
- **Unprivileged**: Few support SOCK_DGRAM IPPROTO_ICMP

### Protocol Issues
- **ICMPv6 pseudo-header**: Some implement incorrectly
- **TTL/Hop Limit**: Few provide control or echo back
- **Checksums**: Some use external libs when simple impl is 10 lines

### Architecture Issues
- **no_std**: None support it
- **Alloc**: Heavy allocations per ping
- **Error handling**: Inconsistent, some panic on malformed packets
- **Monotonic time**: Few use monotonic clocks (CLOCK_MONOTONIC)

### Android-Specific
- **ICMP blocked**: SELinux policies block raw ICMP in user apps
- **No fallback**: No TCP/UDP connect latency fallback
- **Workarounds**: Most recommend exec /system/bin/ping (unreliable)

## What We Need

### Core Features
1. **no_std core**: Pure packet encode/decode, checksums
2. **Minimal size**: No pnet, implement ICMP manually (<50KB)
3. **ICMPv4 + ICMPv6**: Correct pseudo-header checksum
4. **TTL control**: IP_TTL / IPV6_UNICAST_HOPS + recv echo
5. **Stats**: RTT, jitter, loss, percentiles (p50/p95/p99)

### Platform Backends
1. **Unix**: SOCK_DGRAM IPPROTO_ICMP (unprivileged on Linux 3.0+)
2. **Windows**: IcmpSendEcho2 / Icmp6SendEcho2 (proper API)
3. **Fallback**: TCP connect (port 443) + UDP connect latency
4. **Android**: Auto-select fallback when ICMP blocked

### FFI Layer
1. **C ABI**: repr(C) POD structs
2. **No panic**: panic=abort, all results
3. **Minimal**: Only essential symbols exported
4. **Size**: <100KB total for FFI lib

### Improvements Over Existing
- **Size**: 50-100KB vs 1.5-4MB (15-80x smaller)
- **Portability**: Works on Android without root
- **Architecture**: no_std core + platform backends
- **Correctness**: Proper ICMPv6, monotonic time, error handling
- **Features**: TTL control, stats, fallback modes

## Implementation Strategy

### Phase 1: Core (no_std)
- ICMP packet encode/decode
- Checksums (v4 simple, v6 pseudo-header)
- State machine for probe tracking
- Stats accumulation

### Phase 2: Backends (std)
- Unix: SOCK_DGRAM with ancillary control
- Windows: IP Helper ICMP APIs
- Fallback: TCP/UDP connect timing

### Phase 3: FFI
- C ABI with cbindgen
- Poll-based event model
- Thread-safe session management

### Phase 4: Size Optimization
- Strip symbols
- LTO thin/fat
- opt-level="z"
- No unnecessary deps
- cargo-bloat verification

## Size Target
- pingr_core: <20KB
- pingr_os: <30KB
- pingr_ffi: <50KB (total)
- Total: <100KB vs 1.5-4MB in existing solutions