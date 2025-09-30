import 'package:flutter/material.dart';
import 'package:ping/ping.dart';
import 'dart:ffi';
import 'package:ffi/ffi.dart';

void main() {
  runApp(const PingApp());
}

class PingApp extends StatelessWidget {
  const PingApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Ping Demo',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.blue),
        useMaterial3: true,
      ),
      home: const PingPage(),
    );
  }
}

class PingPage extends StatefulWidget {
  const PingPage({super.key});

  @override
  State<PingPage> createState() => _PingPageState();
}

class _PingPageState extends State<PingPage> {
  final _targetController = TextEditingController(text: '8.8.8.8');
  final _results = <String>[];
  var _isRunning = false;

  void _ping() async {
    if (_isRunning) return;

    setState(() {
      _isRunning = true;
      _results.clear();
      _results.add('Starting ping to ${_targetController.text}...');
    });

    try {
      final cfg = malloc<PingConfig>();
      cfg.ref.timeout_ms = 2000;
      cfg.ref.ttl = 64;
      cfg.ref.payload_size = 32;
      cfg.ref.fallback_port = 443;

      final prober = PingProber(_targetController.text, config: cfg.ref);
      malloc.free(cfg);

      prober.start();

      setState(() {
        _results.add('Probe started in ${prober.config.timeout_ms}ms timeout mode');
      });

      for (var i = 0; i < 4; i++) {
        final result = prober.probe();

        setState(() {
          if (result != null) {
            _results.add(
              'Reply: seq=${result.seq} time=${result.rttMs.toStringAsFixed(2)}ms '
              'ttl=${result.ttl} mode=${result.mode.name}'
            );
          } else {
            _results.add('Timeout: seq=${i + 1}');
          }
        });

        if (i < 3) {
          await Future.delayed(const Duration(seconds: 1));
        }
      }

      prober.stop();

      setState(() {
        _results.add('Ping completed');
        _isRunning = false;
      });
    } catch (e) {
      setState(() {
        _results.add('Error: $e');
        _isRunning = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        backgroundColor: Theme.of(context).colorScheme.inversePrimary,
        title: const Text('Ping Demo'),
      ),
      body: Padding(
        padding: const EdgeInsets.all(16.0),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TextField(
              controller: _targetController,
              decoration: const InputDecoration(
                labelText: 'Target IP',
                border: OutlineInputBorder(),
              ),
              enabled: !_isRunning,
            ),
            const SizedBox(height: 16),
            ElevatedButton(
              onPressed: _isRunning ? null : _ping,
              child: Text(_isRunning ? 'Running...' : 'Ping'),
            ),
            const SizedBox(height: 16),
            Expanded(
              child: Container(
                decoration: BoxDecoration(
                  border: Border.all(color: Colors.grey),
                  borderRadius: BorderRadius.circular(4),
                ),
                padding: const EdgeInsets.all(8),
                child: ListView.builder(
                  itemCount: _results.length,
                  itemBuilder: (context, index) {
                    return Padding(
                      padding: const EdgeInsets.symmetric(vertical: 2),
                      child: Text(
                        _results[index],
                        style: const TextStyle(
                          fontFamily: 'monospace',
                          fontSize: 12,
                        ),
                      ),
                    );
                  },
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  @override
  void dispose() {
    _targetController.dispose();
    super.dispose();
  }
}