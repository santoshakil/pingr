import 'dart:ffi';

import 'package:ffi/ffi.dart';

import 'ping_bindings_generated.dart';
import 'src/platform_loader.dart';

export 'ping_bindings_generated.dart';

final DynamicLibrary _dylib = loadLibrary();
final PingBindings _bindings = PingBindings(_dylib);

class Ping {
  Ping._();

  static Pointer<PingSession> createSession(PingConfig config) {
    return _bindings.ping_create_session(config);
  }

  static int startProbe(Pointer<PingSession> session, String target) {
    final ptr = target.toNativeUtf8();
    try {
      return _bindings.ping_start_probe(session, ptr.cast(), target.length);
    } finally {
      calloc.free(ptr);
    }
  }

  static int probeOnce(Pointer<PingSession> session) {
    return _bindings.ping_probe_once(session);
  }

  static PingEvent? pollNext(Pointer<PingSession> session) {
    final event = calloc<PingEvent>();
    try {
      final result = _bindings.ping_poll_next(session, event);
      if (result == 1) {
        return event.ref;
      }
      return null;
    } finally {
      calloc.free(event);
    }
  }

  static void stopSession(Pointer<PingSession> session) {
    _bindings.ping_stop_session(session);
  }

  static void free(Pointer<PingSession> session) {
    _bindings.ping_free(session);
  }
}

class PingProber {
  Pointer<PingSession>? _session;
  final String target;
  final PingConfig config;

  PingProber(this.target, {PingConfig? config})
      : config = config ?? _defaultConfig();

  static PingConfig _defaultConfig() {
    return PingConfig(
      timeout_ms: 5000,
      ttl: 64,
      payload_size: 32,
      fallback_port: 443,
    );
  }

  void start() {
    final cfg = calloc<PingConfig>();
    cfg.ref.timeout_ms = config.timeout_ms;
    cfg.ref.ttl = config.ttl;
    cfg.ref.payload_size = config.payload_size;
    cfg.ref.fallback_port = config.fallback_port;

    _session = Ping.createSession(cfg);
    calloc.free(cfg);

    if (_session == null) {
      throw Exception('Failed to create ping session');
    }

    final result = Ping.startProbe(_session!, target);
    if (result != 0) {
      throw Exception('Failed to start probe: error code $result');
    }
  }

  PingResult? probe() {
    if (_session == null) {
      throw StateError('Session not started');
    }

    final result = Ping.probeOnce(_session!);
    if (result == 0) {
      final event = Ping.pollNext(_session!);
      if (event != null && event.event_type == EventType.Progress) {
        final progress = event.data.progress;
        return PingResult(
          seq: progress.seq,
          rttUs: progress.rtt_us,
          ttl: progress.ttl,
          mode: ProbeMode.values[progress.mode],
        );
      }
    }
    return null;
  }

  void stop() {
    if (_session != null) {
      Ping.stopSession(_session!);
      Ping.free(_session!);
      _session = null;
    }
  }

  void dispose() {
    stop();
  }
}

class PingResult {
  final int seq;
  final int rttUs;
  final int ttl;
  final ProbeMode mode;

  PingResult({
    required this.seq,
    required this.rttUs,
    required this.ttl,
    required this.mode,
  });

  double get rttMs => rttUs / 1000.0;

  @override
  String toString() =>
      'PingResult(seq: $seq, rtt: ${rttMs.toStringAsFixed(2)}ms, ttl: $ttl, mode: $mode)';
}

enum ProbeMode {
  icmpv4(1),
  icmpv6(2),
  tcpFallback(3),
  udpFallback(4);

  final int value;
  const ProbeMode(this.value);
}