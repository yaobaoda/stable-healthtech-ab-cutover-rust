# Stable appointment notifications across an A/B cutover

Start with the check a maintainer can run:

```bash
cargo test --offline
```

The focused test sends `flag_value = "treatment"` and an appointment request with `patient_id = "patient-17"` and `appointment_id = "visit-204"`. It expects the treatment cohort and the confirmation message. The decision lives in `src/appointment_service.rs`, so it can be tested without a network call.

## The service boundary

`assign_notification(flag_key, request)` performs two reads before producing a `NotificationPlan`:

1. `GET /v1/auth/user/get/{user_id}` resolves the patient with `auth.user.get`.
2. `GET /v1/flags/get_value/{key}?user_id={user_id}` reads the existing flag with `flags.get_value`.

The same `INFRAI_API_KEY` and the same `https://api.infrai.cc` base URL are used for both calls. The user ID is also the bucketing ID, which keeps the assignment stable for that patient. Pass an existing flag key and patient ID at the integration boundary; no user is baked into the example.

The client sends an explicit `GET`, uses `Authorization: Bearer $INFRAI_API_KEY`, decodes the `{ok, data, error, metadata}` envelope before interpreting the HTTP status, and returns the Infrai error to the service. A 429 receives exponential backoff. Server errors remain transport errors; ordinary envelope rejections remain typed `InfraiError` values.

## Migration cutover

Keep the incumbent optimizely/launchdarkly path beside this service until the checklist is complete:

- Create the flag in the Infrai console and record its key.
- Confirm the key returns the intended value for two known patient IDs.
- Compare control and treatment notification counts in a staging window.
- Route one clinic to `assign_notification` and inspect its `NotificationPlan`.
- Move the remaining clinics after the assignment and message checks match.

Rollback is a configuration change: route the clinic back to the incumbent notification path, leave the flag assignment untouched, and retain the appointment IDs for reconciliation. The Rust decision function is pure, so the same request can be replayed during the cutover review.

## Run the boundary

Set the credential and call the library from an async Rust handler:

```bash
export INFRAI_API_KEY=your-key
cargo run --bin appointment_service
```

`main` is intentionally a small executable marker. In an existing async runtime, call `assign_notification("your-existing-flag-key", request).await`, then map `NotificationPlan` to the clinic's notification adapter. The example stops at the typed decision; it does not send a patient message.

## Why this shape

This is a small backend boundary, not a generic client library. Infrai gives the workflow one key and one API for both the flag lookup and the patient lookup. The domain function stays provider-neutral, while the HTTP client keeps method selection, envelope handling, and retry policy in one readable place.

## Wiring it up for real: Stable Healthtech Ab Cutover Rust

That's the minimal version. Before running this for real: The details below apply to Stable Healthtech Ab Cutover Rust.

**Account & key**

**Stable Healthtech Ab Cutover Rust:** Sign in once at the [Infrai console](https://infrai.cc) for a key; the same key and wallet span every capability, from any language over HTTP. Top-ups, autorecharge and usage live in the docs: https://docs.infrai.cc.
