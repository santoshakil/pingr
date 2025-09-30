use pingr_core::Stats;
use pingr_os::Config;
use std::env;
use std::net::IpAddr;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <target>", args[0]);
        eprintln!("Example: {} 8.8.8.8", args[0]);
        std::process::exit(1);
    }

    let target_str = &args[1];
    let target: IpAddr = match target_str.parse() {
        Ok(ip) => ip,
        Err(e) => {
            eprintln!("Invalid IP address '{}': {}", target_str, e);
            std::process::exit(1);
        }
    };

    let config = Config {
        timeout: Duration::from_secs(2),
        ttl: 64,
        payload_size: 32,
        fallback_port: 443,
    };

    let mut prober = match pingr_os::create_prober(target, &config) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Failed to create prober: {:?}", e);
            std::process::exit(1);
        }
    };

    println!("PING {} using {:?} mode", target, prober.mode());
    println!();

    let mut stats = Stats::new();
    let count = 4;
    let id = std::process::id() as u16;

    for seq in 1..=count {
        stats.add_sent();

        match prober.probe(target, id, seq) {
            Ok(result) => {
                stats.add_recv(result.rtt_us);
                println!(
                    "Reply from {}: seq={} time={:.2}ms ttl={} mode={:?}",
                    target,
                    result.seq,
                    result.rtt_us as f64 / 1000.0,
                    result.ttl,
                    result.mode
                );
            }
            Err(e) => {
                println!("Request timeout for seq={} ({:?})", seq, e);
            }
        }

        if seq < count {
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    println!();
    println!("--- {} ping statistics ---", target);
    println!(
        "{} packets transmitted, {} received, {}% packet loss",
        stats.sent, stats.recv, stats.loss_percent
    );

    if stats.recv > 0 {
        println!(
            "rtt min/avg/max = {:.2}/{:.2}/{:.2} ms",
            stats.rtt_min_us as f64 / 1000.0,
            stats.rtt_avg_us as f64 / 1000.0,
            stats.rtt_max_us as f64 / 1000.0
        );
    }
}