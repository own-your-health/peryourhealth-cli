# Changelog

## 0.2.0

- **Breaking: a command that nobody watches no longer waits for ever for the
  keychain.** Without a terminal it ends after 60 seconds with exit 3
  (`key_not_read`). Do not run it again at once, since each run raises another
  dialog: answer the dialog, or run `peryourhealth auth key` at the screen and choose
  Always Allow. `PERYOURHEALTH_KEYCHAIN_WAIT` sets another wait in seconds, `0` for none.
- **Breaking: a missing, unknown or malformed `--profile` has `error.reason`**
  `profile_required`, `profile_unknown` or `profile_invalid`. Exit 2, as before.
- `auth-reset/v1` is the family's document: `entries_removed`,
  `ended_at_provider: false` and a `remedy`. `sessions_removed`, the same count,
  is deprecated and goes at the next minor version.
- New: `auth key` reads the vault's key past every cache and says whether macOS
  asked (`auth-key/v1`). It takes no `--profile`.
- cli-common v0.57.0 and medical-common v0.6.21.

Upgrading and going back: README, "Upgrading to 0.2.0".

## v0.1.0 — 2026-12-12

The first release: the sign-in and `api`. The bill commands come once the
signed-in pages are mapped. Breaking against builds of `main` before it:

- **Every command that uses a sign-in names its profile with `--profile`.**
  `PERYOURHEALTH_PROFILE` is no longer read. Without the flag it is exit 2,
  listing the configured profiles, before the keychain is read or a request
  made.
- **`profiles add` and `profiles remove` print `profile-change/v1`**
  (`action`, `name`), not `profile-add/v1` and `profile-remove/v1`. Adding a
  configured profile is exit 2 (was 0 with `added: false`), and removing one
  that is not is exit 2 (was 4).
- **A keychain that is out of reach is exit 5 (was 1)**,
  `error.reason` `keychain_unreachable`: the process outlived its login session,
  or runs with another HOME. A vault key that was not given is exit 1 as before,
  now with `error.reason` `key_not_read`.

Also:

- `profiles rename <FROM> <TO>`: the profile stays signed in. `profiles
  leftovers` lists what is kept that no profile in the config has; `--remove
  <STORAGE_NAME>` deletes one after asking. A profile added from now on keeps
  what it has under a storage name of its own, so one removed and added again
  starts signed out.
- `auth login` reads the vault's key before the window opens or stdin is read,
  and stores nothing for a profile that was removed meanwhile.
- Cookies the site changes are written back under a lock, and not for a profile
  that was removed meanwhile.
- `auth logout` leaves the browser profile in place when the session could not
  be deleted. `profiles remove` starts with the browser profile, and removes
  nothing while Chrome is open on it or the keychain is out of reach.
- `auth reset` says that it covers every `--config` and that PerYourHealth is not told.
- Two peryourhealth commands that change the config at once both land.
- cli-common v0.56.0 and medical-common v0.6.17. Building needs Rust 1.89.
- While `PERYOURHEALTH_KEYCHAIN_SERVICE` names a test's keychain service, a command
  that would send a request without a loopback `PERYOURHEALTH_BASE_URL` is exit 2
  before sending it, so a test run never reaches www.peryourhealth.com.
- A page the site does not have (HTTP 404) is exit 4, not found, as the
  family's exit codes say; it was exit 5.
- The bill's code systems, price components, document types, `Money` and totals come from
  `pk_med_records::bill` (DESIGN §1.10) instead of the CLI's own copy. Two
  displays change to the profile's: `insurance-adjustment` is "Insurance
  adjustment" (was "Adjustment") and `patient-responsibility` is "Patient
  responsibility" (was "Patient owes"). Codes, types, amounts and ids
  are unchanged.
- `peryourhealth`: a patient's bills from PerYourHealth (Optum), read-only.
- `profiles list|add|remove`; every command that reads the site takes
  `--profile`.
- `auth login --browser` signs in through a Chrome window in the profile's
  own browser profile (PerYourHealth ID, then One Healthcare ID);
  `auth status|logout|reset`.
- `api GET <PATH>` reads a signed-in page under `/Full/`; payment, sign-in
  and settings paths are refused before a request.
- `config path|show`, `info`, `completions`, `self-update`.
- The repository moved to own-your-health
  (github.com/own-your-health/peryourhealth-cli); `self-update`, `cargo
  install --git` and the medical-common dependency follow it.
- `url` 2.5.9, for RUSTSEC-2026-0592 (a stack overflow in `Url::origin()`).
- CI's `security` job runs the gitleaks CLI 8.30.1, pinned by checksum, over
  the whole history: gitleaks-action needs a paid license on an
  organization's repository.
- The bill model (`src/bill.rs`, docs/fhir.md) follows medrec's bill
  mapping, as flywire's does: every `Money` value is a JSON number in the
  bill's decimal spelling (`125.00`, kept by serde_json's
  `arbitrary_precision`); a bill without lines holds its date of service
  in a ChargeItem of its own; `totalPriceComponent` is the bill's
  breakdown, its billed amount the `base` `billed` component, and
  `totalGross` equals `totalNet`, what the patient owes; a payment's
  detail names the provider paid (`payee`), with the bill's amount when
  it paid one bill alone, and `paymentIssuer` is dropped; statements and
  receipts are typed in `urn:pk-med:doc-type`, and a statement's
  `context.related` names its Account.

Upgrading and going back: README, "Upgrading to 0.1.0".
