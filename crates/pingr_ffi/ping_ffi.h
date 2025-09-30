/* Ping FFI - C bindings for cross-platform ICMP ping */

#ifndef PING_FFI_H
#define PING_FFI_H

/* This file is auto-generated. Do not edit manually. */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef enum EventType {
  Progress = 1,
  Summary = 2,
  Error = 3,
} EventType;

typedef struct PingSession PingSession;

typedef struct PingConfig {
  uint32_t timeout_ms;
  uint8_t ttl;
  uint16_t payload_size;
  uint16_t fallback_port;
} PingConfig;

typedef struct ProgressEvent {
  uint16_t seq;
  uint32_t rtt_us;
  uint8_t ttl;
  uint8_t mode;
} ProgressEvent;

typedef struct SummaryEvent {
  uint32_t sent;
  uint32_t recv;
  uint32_t rtt_min_us;
  uint32_t rtt_avg_us;
  uint32_t rtt_p95_us;
  uint8_t loss_percent;
} SummaryEvent;

typedef struct ErrorEvent {
  uint32_t code;
  char message[128];
} ErrorEvent;

typedef union EventData {
  struct ProgressEvent progress;
  struct SummaryEvent summary;
  struct ErrorEvent error;
} EventData;

typedef struct PingEvent {
  enum EventType event_type;
  union EventData data;
} PingEvent;

struct PingSession *ping_create_session(const struct PingConfig *cfg);

int32_t ping_start_probe(struct PingSession *session, const char *target, uintptr_t target_len);

int32_t ping_probe_once(struct PingSession *session);

int32_t ping_poll_next(struct PingSession *session, struct PingEvent *out);

void ping_stop_session(struct PingSession *session);

void ping_free(struct PingSession *session);

#endif  /* PING_FFI_H */
