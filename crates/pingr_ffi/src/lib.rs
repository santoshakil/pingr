use std::net::IpAddr;
use std::os::raw::c_char;
use std::panic;
use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pingr_os::{Config, ProbeDriver};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PingConfig {
    pub timeout_ms: u32,
    pub ttl: u8,
    pub payload_size: u16,
    pub fallback_port: u16,
}

impl Default for PingConfig {
    fn default() -> Self {
        Self {
            timeout_ms: 5000,
            ttl: 64,
            payload_size: 32,
            fallback_port: 443,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub enum EventType {
    Progress = 1,
    Summary = 2,
    Error = 3,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ProgressEvent {
    pub seq: u16,
    pub rtt_us: u32,
    pub ttl: u8,
    pub mode: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SummaryEvent {
    pub sent: u32,
    pub recv: u32,
    pub rtt_min_us: u32,
    pub rtt_avg_us: u32,
    pub rtt_p95_us: u32,
    pub loss_percent: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ErrorEvent {
    pub code: u32,
    pub message: [c_char; 128],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union EventData {
    pub progress: ProgressEvent,
    pub summary: SummaryEvent,
    pub error: ErrorEvent,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PingEvent {
    pub event_type: EventType,
    pub data: EventData,
}

struct SessionInner {
    prober: Option<Box<dyn ProbeDriver>>,
    target: IpAddr,
    config: Config,
    seq: u16,
    id: u16,
    stats: pingr_core::Stats,
    events: Vec<PingEvent>,
}

pub struct PingSession {
    inner: Arc<Mutex<SessionInner>>,
}

/// # Safety
/// `cfg` must be either null or point to a valid PingConfig
#[no_mangle]
pub unsafe extern "C" fn ping_create_session(cfg: *const PingConfig) -> *mut PingSession {
    let result = panic::catch_unwind(|| {
        let cfg = if cfg.is_null() {
            PingConfig::default()
        } else {
            unsafe { *cfg }
        };

        let config = Config {
            timeout: Duration::from_millis(cfg.timeout_ms as u64),
            ttl: cfg.ttl,
            payload_size: cfg.payload_size as usize,
            fallback_port: cfg.fallback_port,
        };

        let session = PingSession {
            inner: Arc::new(Mutex::new(SessionInner {
                prober: None,
                target: "127.0.0.1".parse().unwrap(),
                config,
                seq: 0,
                id: std::process::id() as u16,
                stats: pingr_core::Stats::new(),
                events: Vec::new(),
            })),
        };

        Box::into_raw(Box::new(session))
    });

    result.unwrap_or(ptr::null_mut())
}

/// # Safety
/// `session` must point to a valid PingSession, `target` must point to valid UTF-8 bytes of length `target_len`
#[no_mangle]
pub unsafe extern "C" fn ping_start_probe(
    session: *mut PingSession,
    target: *const c_char,
    target_len: usize,
) -> i32 {
    let result = panic::catch_unwind(|| {
        if session.is_null() || target.is_null() {
            return -1;
        }

        let session = unsafe { &*session };
        let target_bytes = unsafe { std::slice::from_raw_parts(target as *const u8, target_len) };
        let target_str = match std::str::from_utf8(target_bytes) {
            Ok(s) => s,
            Err(_) => return -1,
        };
        let target_ip: IpAddr = match target_str.parse() {
            Ok(ip) => ip,
            Err(_) => return -1,
        };

        let mut inner = match session.inner.lock() {
            Ok(i) => i,
            Err(_) => return -1,
        };

        inner.target = target_ip;
        inner.prober = pingr_os::create_prober(target_ip, &inner.config).ok();
        inner.seq = 0;
        inner.stats = pingr_core::Stats::new();
        inner.events.clear();

        0
    });

    result.unwrap_or(-1)
}

/// # Safety
/// `session` must point to a valid PingSession
#[no_mangle]
pub unsafe extern "C" fn ping_probe_once(session: *mut PingSession) -> i32 {
    let result = panic::catch_unwind(|| {
        if session.is_null() {
            return -1;
        }

        let session = unsafe { &*session };
        let mut inner = match session.inner.lock() {
            Ok(i) => i,
            Err(_) => return -1,
        };

        if inner.prober.is_none() {
            return -1;
        }

        inner.seq += 1;
        inner.stats.add_sent();

        let target = inner.target;
        let id = inner.id;
        let seq = inner.seq;

        match inner.prober.as_mut().unwrap().probe(target, id, seq) {
            Ok(probe_result) => {
                inner.stats.add_recv(probe_result.rtt_us);

                let event = PingEvent {
                    event_type: EventType::Progress,
                    data: EventData {
                        progress: ProgressEvent {
                            seq: probe_result.seq,
                            rtt_us: probe_result.rtt_us,
                            ttl: probe_result.ttl,
                            mode: probe_result.mode as u8,
                        },
                    },
                };
                inner.events.push(event);
                0
            }
            Err(_) => -2,
        }
    });

    result.unwrap_or(-1)
}

/// # Safety
/// `session` and `out` must point to valid PingSession and PingEvent respectively
#[no_mangle]
pub unsafe extern "C" fn ping_poll_next(session: *mut PingSession, out: *mut PingEvent) -> i32 {
    let result = panic::catch_unwind(|| {
        if session.is_null() || out.is_null() {
            return -1;
        }

        let session = unsafe { &*session };
        let mut inner = match session.inner.lock() {
            Ok(i) => i,
            Err(_) => return -1,
        };

        if let Some(event) = inner.events.pop() {
            unsafe { *out = event };
            1
        } else {
            0
        }
    });

    result.unwrap_or(-1)
}

/// # Safety
/// `session` must point to a valid PingSession
#[no_mangle]
pub unsafe extern "C" fn ping_stop_session(session: *mut PingSession) {
    let _ = panic::catch_unwind(|| {
        if !session.is_null() {
            let session = unsafe { &*session };
            if let Ok(mut inner) = session.inner.lock() {
                inner.prober = None;
            }
        }
    });
}

/// # Safety
/// `session` must point to a valid PingSession and must not be used after this call
#[no_mangle]
pub unsafe extern "C" fn ping_free(session: *mut PingSession) {
    let _ = panic::catch_unwind(|| {
        if !session.is_null() {
            unsafe {
                let _ = Box::from_raw(session);
            }
        }
    });
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");