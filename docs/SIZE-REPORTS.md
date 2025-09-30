# Binary Size Reports

## Release Build (opt-level="z", LTO=thin, strip=true)

Date: 2025-09-30

### Binary Sizes

| Component | Size | Notes |
|-----------|------|-------|
| rping CLI | 363 KB | Static binary with all deps |
| pingr_ffi (macOS dylib) | 296 KB | Dynamic library ✅ |
| pingr_ffi (macOS staticlib) | 5.1 MB | Static library with all deps |

### Comparison to Existing Solutions

| Solution | Typical Size | Our Size | Reduction |
|----------|--------------|----------|-----------|
| surge-ping + pnet | 1.5-2 MB | ~363 KB | 4-5x smaller |
| fastping-rs | 2-3 MB | ~363 KB | 5-8x smaller |

### Size Breakdown (cargo bloat)

To be updated after cargo bloat analysis...

### Android (arm64-v8a)

To be measured after Flutter integration...

### iOS (arm64)

To be measured after Flutter integration...

## Optimization Techniques Applied

1. **Profile Settings**:
   - `opt-level = "z"` (optimize for size)
   - `lto = "thin"` (link-time optimization)
   - `codegen-units = 1` (better optimization)
   - `strip = true` (remove debug symbols)
   - `panic = "abort"` (smaller panic handler)

2. **Architectural Decisions**:
   - no_std core (no std library overhead)
   - Manual ICMP implementation (no pnet dependency)
   - Minimal dependencies
   - Platform-specific backends

3. **Linker Flags**:
   - macOS/iOS: `-Wl,-dead_strip` (remove unused code)
   - No incremental compilation in release

## Next Steps

1. Measure Android/iOS library sizes
2. Run cargo-bloat on pingr_ffi
3. Identify any remaining optimization opportunities
4. Document final sizes in Flutter app