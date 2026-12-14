# peryourhealth

Unofficial; not affiliated with or endorsed by Optum, Inc. or PerYourHealth.

`peryourhealth` is a read-only command line for a patient's own medical bills
on [PerYourHealth](https://www.peryourhealth.com), the patient billing site
Optum runs for many physician groups and hospitals. It signs in as you,
reads what the site shows you, and prints it or writes it as FHIR R4 for a
personal medical-records store (`records-stream/v1`, the `health-records/v1`
profile of [medical-common](https://github.com/own-your-health/medical-common),
read by `medrec import --from peryourhealth`). It never pays, schedules or
cancels a payment, changes a setting, or sends a message.

Status: sign-in and `api` work. The bill commands (`accounts`, `bills`,
`payments`, `patients`, `records export`, `documents`) come once the
signed-in pages are mapped (`docs/api.md`).

## Who it is for

Anyone whose statement from a provider names PerYourHealth and prints a
"PerYourHealth ID": you sign in with that ID and a One Healthcare ID, Optum's
sign-in, which the site lets you create on the way.

No developer registration is needed. PerYourHealth publishes no API and no
developer program, so there is no app to register and no key to request:
`peryourhealth` reads the same pages your browser reads once you are signed
in (`docs/api.md`).

## Install

```sh
cargo install --git https://github.com/own-your-health/peryourhealth-cli --locked
# or download a release, peryourhealth-<target>.tar.gz (macOS Apple Silicon or
# Intel, Linux x86_64), put `peryourhealth` on your PATH; later: peryourhealth self-update
```

It needs Google Chrome for the sign-in (`PERYOURHEALTH_CHROME` names another
Chromium-based browser), and the macOS keychain or, on Linux, a Secret
Service keyring such as GNOME Keyring for the stored session.

## Quick start

```sh
peryourhealth profiles add me                          # one profile per One Healthcare ID
peryourhealth auth login --browser --profile me        # a Chrome window opens; sign in there
peryourhealth auth status --profile me
peryourhealth api GET /Full/Services --profile me      # the services page, as the site serves it
```

Every command that reads the site or uses its sign-in takes `--profile
<NAME>`, before or after the command. Without it the command is exit 2 and
lists the configured profiles, before the keychain is read or a request made.
There is no default, no environment variable names one, and a lone profile is
never picked. `--json` on every command
prints one schema-tagged document.

## What needs a person

`auth login --browser` opens Chrome on PerYourHealth's sign-in page, in a
browser profile kept for that `peryourhealth` profile, and waits up to 10
minutes. On the site's own pages you:

1. enter the PerYourHealth ID printed on your statement (the whole of it,
   with its `*` or `-`) and click Next;
2. click "Continue to One Healthcare ID";
3. sign in to One Healthcare ID (or create one there) with your user name,
   password and the code it sends.
4. back on PerYourHealth, choose Full Access (not Quick Payment, which is
   the payment path), enter the statement's Access Key and the patient's
   date of birth, and click "Sign in to full account view". Whether this is
   asked at every sign-in or only the first time is not yet known.

`peryourhealth` never sees your password or the code. Once the site shows
you signed in, it reads the session's cookies, checks them with one read of
the services page, stores them encrypted (`SECURITY.md`) and closes the
window.

How long a sign-in lasts has not been measured yet. When the site has ended
it, a read exits 3 and prints the command that signs in again:
`peryourhealth auth login --browser --profile <NAME> --overwrite`.

## Commands

| Command | Output |
|---|---|
| `profiles list\|add\|rename\|remove\|leftovers` | `profile-list/v1`, `profile-change/v1`, `profile-leftovers/v1`, `profile-leftover-removed/v1` |
| `auth login --browser`, `auth status\|logout` | `auth-login/v1`, `auth-status/v1`, `auth-logout/v1` |
| `auth reset [--force]` | `auth-reset/v1`, the family's: `entries_removed`, and `sessions_removed`, the same count, deprecated: it goes at the next minor version; `ended_at_provider: false`, since PerYourHealth is not told; `remedy`, the command that signs in again. No profile |
| `auth key [--no-dialog\|--wait <SECONDS>]` | `auth-key/v1`: reads the vault's key past every cache and says whether macOS asked. No profile. Run it once at the screen after an install or an update and choose Always Allow |
| `api GET <PATH>` | a signed-in page under `/Full/`, as it came |
| `info` | `cli-info/v1` |

| Exit code | When |
| --- | --- |
| 0 | ok |
| 1 | other errors. From the keychain: the vault's key is lost (`peryourhealth auth reset`), what is stored does not read (`peryourhealth auth logout`), or the key was not given at a terminal: its dialog was denied there, or the keychain is locked; nothing is lost, so run the command again and allow it. While the dialog is open the command waits |
| 2 | usage |
| 3 | signed out: sign in again. Also the vault's key not given with nobody to answer: a read without a terminal that waited 60 seconds for its dialog (`PERYOURHEALTH_KEYCHAIN_WAIT` sets another wait in seconds, `0` for none; do not run it again at once, since each run raises another dialog: answer it, or run `peryourhealth auth key` at the screen), `profiles leftovers` with `--no-dialog` or `--wait`, and `auth key` whenever it did not get the key (a denied dialog, `--no-dialog` when one is needed, `--wait` ran out) |
| 4 | not found |
| 5 | PerYourHealth or the network failed; the keychain is out of reach (`error.reason` is `keychain_unreachable`: the process outlived its login session, or runs with another HOME); or another peryourhealth held the session lock for too long. After that last one `auth logout` has deleted the session: run it again to finish |
| 6 | a destructive command (`auth reset`, `profiles remove`, `profiles leftovers --remove`) without a terminal to ask on and without `--force` |

A key that was not given has `error.reason` `key_not_read`, whatever the exit
code: exit 1 at a terminal, exit 3 without one past its wait, and exit 3 from
`auth key` always (cli-common's `auth key` contract, DESIGN.md §1.4). A script
that must tell "allow the keychain's dialog" from "sign in again" reads
`error.reason`.

## Profiles

A storage name is a profile's own and never changes: the name the profile was
added with, or for one added since `profiles rename` came, that name and 16
random hex digits (`storage_name` in the config). So a profile removed and
added again, or a config made anew, starts signed out.

`profiles leftovers` lists what is kept that no profile in this config has, and
`--remove <STORAGE_NAME>` deletes one after asking. Another `--config` of yours
may still use a listed one.

`auth logout` removes the session, then the browser profile. `profiles remove`
starts with the browser profile and, while Chrome is open on it, removes
nothing. `auth reset` removes the sessions of every `--config`: they share one
vault. PerYourHealth is not told of a removal.

### Upgrading to 0.2.0

Nothing to do for sign-ins. Scripts change where they relied on one of these:

- `auth-reset/v1` counts what went as `entries_removed`, with
  `ended_at_provider: false` and a `remedy`. `sessions_removed`, the same count,
  is still there and deprecated: it goes at the next minor version.
- A command that nobody watches no longer waits for ever for the keychain:
  without a terminal it ends after 60 seconds with exit 3 (`key_not_read`).
  `PERYOURHEALTH_KEYCHAIN_WAIT` sets another wait in seconds, `0` for none. At a terminal
  nothing changes.
- A missing, unknown or malformed `--profile` has a reason in the JSON error:
  `profile_required`, `profile_unknown`, `profile_invalid`. Exit 2, as before.
- New: `auth key`.

Going back to 0.1.0 needs nothing: the config and the vault are as 0.1.0 left
them.

### Upgrading to 0.1.0

Nothing to do for sign-ins: the profiles you have keep their names,
sessions, browser profiles and settings. Scripts change where they relied on one of these:

- `PERYOURHEALTH_PROFILE` is not read. Pass `--profile`.
- `profiles add` and `profiles remove` print `profile-change/v1`.
- `profiles add` of a configured profile is exit 2 (it was 0), and `profiles
  remove` of one that is not is exit 2 (it was 4). A setup step that may run
  twice checks `profiles list --json` first.
- A keychain that is out of reach (the process outlived its login session, or
  runs with another HOME) is exit 5 (it was 1), with `error.reason`
  `keychain_unreachable`. A vault key that was not given is exit 1 as before,
  now with `error.reason` `key_not_read`.

Going back to an earlier build works until a profile is added or renamed. After that
an earlier build refuses the config (exit 1, "was written by a newer version") and
changes nothing. Before going back, remove each profile added since and rename
each renamed one back, with this release. A profile removed for this is added
and signed in again there.

## PerYourHealth's terms and automated access

www.peryourhealth.com links no terms of use; its sign-in page says the
system "is for the use of authorized users only" and that activity on it is
monitored. Optum's general Terms of Use forbid using "software or other
means to access, 'scrape,' 'crawl,' or 'spider'" its online services, and
copying or harvesting data from them; whether they cover this site, which
does not link them, is not stated. One Healthcare ID has terms of its own,
shown on its sign-in page. `peryourhealth` reads only what your own sign-in
shows you, one request at a time and spaced apart, and never writes
anything; you sign in yourself, in Chrome. Whether that suits you under
those terms is your call; Optum could change the site at any time.

## Privacy

Bills stay on your machine: `peryourhealth` prints them or pipes them to your
own records store, and contacts no server but www.peryourhealth.com (and
GitHub for `self-update`). The repository holds no personal data; its
fixtures are synthetic.

## License

Copyright (C) 2026 piekstra. Licensed under the GNU Affero General Public License, version 3 only (AGPL-3.0-only); see LICENSE.
