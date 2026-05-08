# Palpebra

Palpebra is a local, deterministic Rust TUI/CLI for **stye/chalazion eyelid-bump care boundaries**. It helps create a conservative action card before someone squeezes, lances, overheats a compress, keeps wearing contacts/makeup through symptoms, or forgets the timeline needed for an eye-care visit.

It implements a feasible safety-focused subset of the winning spec:

1. **Conservative red-flag route-away screening** for vision change/loss, severe eye pain, rapidly worsening redness/swelling, spreading facial/periorbital swelling, fever/systemic illness, trauma, chemical exposure, painful contact-lens red eye, severe headache/light sensitivity, inability to open the eye, and immune-risk infection signs.
2. **Stye/chalazion pattern classification** using location, tenderness/pain, duration/onset, firmness, crusting/drainage, and recurrence context.
3. **Safe home-care plan generation** with warm moist compress boundaries, burn-prevention language, no squeezing/popping/lancing/needles/aggressive massage, hygiene steps, contact-lens and makeup pause prompts, and follow-up timing.
4. **Clinician-ready export** summarizing episode location, onset, pain/redness/swelling, vision status, contact/makeup context, compress attempts, recurrence, red flags, and professional questions.

## Safety disclaimer

Palpebra is **not** a diagnosis engine. It does not interpret photos, rule out eyelid tumors, prescribe antibiotics or steroid drops, recommend drainage, or replace an optometrist, ophthalmologist, primary-care clinician, urgent care, emergency care, poison-control instructions, or existing clinician guidance.

If urgent symptoms are present — especially vision changes, severe eye pain, rapidly worsening redness/swelling, spreading swelling, fever/systemic illness, trauma, chemical exposure, painful contact-lens red eye, severe headache/light sensitivity, inability to open the eye, or immune compromise with infection signs — Palpebra routes away from routine compress-only advice.

## Install / build

From the scaffolded project directory:

```bash
cd ~/builds/palpebra
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
```

The release binary will be at:

```bash
./target/release/palpebra
```

## Usage examples

Print a complete non-interactive demo report, safe for cron and CI:

```bash
./target/release/palpebra --demo
```

Run a built-in scenario report:

```bash
./target/release/palpebra --scenario stye
./target/release/palpebra --scenario chalazion
./target/release/palpebra --scenario urgent
./target/release/palpebra --scenario recurrent
./target/release/palpebra --scenario uncertain
```

Emit a JSON action card:

```bash
./target/release/palpebra --scenario recurrent --json
```

Load a user-entered episode from JSON:

```bash
./target/release/palpebra --input episode.json
```

Launch the interactive TUI when a real terminal is attached (Palpebra automatically avoids raw mode in non-TTY environments):

```bash
./target/release/palpebra --scenario stye --tui
```

Force a text report even in a terminal:

```bash
./target/release/palpebra --scenario stye --report
```

In non-TTY environments, Palpebra automatically prints a full domain-specific report instead of entering raw terminal mode.

## JSON input shape

The JSON input is the serialized `EyelidEpisode` model from `src/lib.rs`. The easiest way to inspect the model is to read the Rust structs or emit JSON from tests/examples. Core fields include:

- `profile`: nickname, age band, contact-lens use, eye-makeup use, recurrence, blepharitis/rosacea context, immune context, clinician instructions
- `eye_side`, `lid_side`, `location_zone`, `onset_speed`, `recurrence_index`
- `finding`: pain, tenderness, redness, swelling, firmness, crusting/discharge, watery/scratchy symptoms, vision change, persistent weeks
- `safety`: urgent route-away flags
- `hygiene`: contacts/makeup, shared items, rubbing, attempted squeeze/lance
- `compress_attempts`: duration, frequency, heat source, clean cloth, too-hot warning, worsening

## Test commands

```bash
cd ~/builds/palpebra
export PATH="$HOME/.cargo/bin:$PATH"
cargo test
cargo build --release
./target/release/palpebra --demo
```

## Project structure

- `src/lib.rs` — domain data models, deterministic rule engine, care-boundary plan generator, clinician export, and unit tests.
- `src/main.rs` — thin CLI/TUI interface with TTY detection and non-TTY fallback reports.
- `tests/cli.rs` — integration tests for help, demo, urgent route-away, chalazion, and JSON output.
- `.gitignore` — ignores Rust build artifacts and tournament sentinel files without hiding source.

## Boundaries

Palpebra is specifically about eyelid-bump care boundaries around stye/chalazion-like patterns. It is not a contact-lens replacement scheduler, allergy/rash detective, screen-break app, generic appointment tracker, home-remedy app, or eyelid-lesion removal tool.
