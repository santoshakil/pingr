use core::cmp::{max, min};

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Stats {
    pub sent: u32,
    pub recv: u32,
    pub rtt_min_us: u32,
    pub rtt_max_us: u32,
    pub rtt_avg_us: u32,
    pub rtt_p50_us: u32,
    pub rtt_p95_us: u32,
    pub rtt_p99_us: u32,
    pub jitter_us: u32,
    pub loss_percent: u8,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            sent: 0,
            recv: 0,
            rtt_min_us: u32::MAX,
            rtt_max_us: 0,
            rtt_avg_us: 0,
            rtt_p50_us: 0,
            rtt_p95_us: 0,
            rtt_p99_us: 0,
            jitter_us: 0,
            loss_percent: 0,
        }
    }

    pub fn add_sent(&mut self) {
        self.sent += 1;
        self.update_loss();
    }

    pub fn add_recv(&mut self, rtt_us: u32) {
        self.recv += 1;
        self.rtt_min_us = min(self.rtt_min_us, rtt_us);
        self.rtt_max_us = max(self.rtt_max_us, rtt_us);

        let total = self.rtt_avg_us as u64 * (self.recv as u64 - 1) + rtt_us as u64;
        self.rtt_avg_us = (total / self.recv as u64) as u32;

        self.update_loss();
    }

    fn update_loss(&mut self) {
        if self.sent > 0 {
            let lost = self.sent.saturating_sub(self.recv);
            self.loss_percent = ((lost as u64 * 100) / self.sent as u64) as u8;
        }
    }

    pub fn loss_count(&self) -> u32 {
        self.sent.saturating_sub(self.recv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_basic() {
        let mut s = Stats::new();
        assert_eq!(s.sent, 0);
        assert_eq!(s.recv, 0);

        s.add_sent();
        assert_eq!(s.sent, 1);
        assert_eq!(s.loss_percent, 100);

        s.add_recv(1000);
        assert_eq!(s.recv, 1);
        assert_eq!(s.rtt_min_us, 1000);
        assert_eq!(s.rtt_max_us, 1000);
        assert_eq!(s.rtt_avg_us, 1000);
        assert_eq!(s.loss_percent, 0);
    }

    #[test]
    fn test_stats_loss() {
        let mut s = Stats::new();
        for _ in 0..10 {
            s.add_sent();
        }
        for _ in 0..7 {
            s.add_recv(1000);
        }
        assert_eq!(s.sent, 10);
        assert_eq!(s.recv, 7);
        assert_eq!(s.loss_percent, 30);
        assert_eq!(s.loss_count(), 3);
    }

    #[test]
    fn test_stats_rtt() {
        let mut s = Stats::new();
        s.add_sent();
        s.add_recv(1000);
        s.add_sent();
        s.add_recv(2000);
        s.add_sent();
        s.add_recv(3000);

        assert_eq!(s.rtt_min_us, 1000);
        assert_eq!(s.rtt_max_us, 3000);
        assert_eq!(s.rtt_avg_us, 2000);
    }
}