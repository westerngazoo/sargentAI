# Roadmap

The single source of truth for what is being built and in what order — for the
project named in `project-specifics.md`. Milestones group requirements; each
requirement is realized by one or more specs. Nothing moves without passing the
requirement loop in [`CLAUDE.md`](CLAUDE.md) §4.

## Status legend

`Backlog` → `Discussing` → `Spec'd` → `In progress` → `In review` → `Done`

Additionally: `Draft` — the requirement is recorded but not yet accepted;
`Parked` — deliberately shelved; `Regressed` — was done, then broken by a later
change (points at the requirement that rebuilds it).

## Milestones

### M0 — Foundation  ·  *complete*

Adopt the methodology and prepare the repository.

| Item | Status |
|------|--------|
| Methodology files in place (`CLAUDE.md`, `requirements/`, `specs/`, agents) | Done |
| `project-specifics.md` filled in | Done |
| `.gitignore` in place | Done |
| Source brief ingested at `docs/fitness_ai_project.md` | Done |
| Roadmap (this file) seeded with M0–M8 and R-0001–R-0026 | Done |
| Toolchain confirmed against real workspaces | Done — Rust 1.95.0 + Flutter 3.44.0, pinned in R-0001 |
| First requirement (R-0001) discussed | Done — full loop completed; merged via PR #1 |

### M1 — Backend skeleton, auth, profile

The two-stack monorepo exists, CI is green, and a user can be created and
authenticated against a real backend.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0001 | Monorepo scaffold: Rust workspace under `/backend`, Flutter app under `/mobile`, Docker base image, GitHub Actions CI green | SPEC-0001 | Done |
| R-0002 | User authentication (JWT HS256, 24h, argon2id; OAuth2 deferred to its own R; Postgres + sqlx introduced) | SPEC-0002 | Done |
| R-0060 | Forgotten password: reset by emailed single-use link (OWASP pattern), sessions end on reset, Cloudflare Email Service | SPEC-0060 (accepted, #152) | **In review**: implemented and merged via #153, with a named-sender fix in #154. QA sign-off is not yet recorded in the requirement file |
| R-0003 | User profile CRUD (age, height, weight, goals, body stats) | SPEC-0003 | Done |

### M2 — Logging core

Server-side persistence of every signal the model will eventually consume.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0004 | Workout log: exercises, sets, reps, weight, RPE — model + REST endpoints | SPEC-0004 | Done |
| R-0005 | Nutrition log: protein/carbs/fat/calories — model + REST endpoints (manual entry only; barcode scan deferred) | SPEC-0005 | Done |
| R-0006 | Photo session: multipart upload through the API to an `ObjectStore` seam (local-fs now, S3 at R-0026), metadata in Postgres; flexible photo list w/ optional angle; owner-only byte download; cross-user → 404 | SPEC-0006 | Done |

### M3 — Flutter MVP (thin client)

The user can do everything M1–M2 expose, from a phone. The milestone opens with
the app architecture + auth shell (R-0007), then each feature logger is a thin
screen on top of it.

> **Differentiator fast-track (owner decision, 2026-06-10).** The build order is
> re-sequenced onto the path that ships the product's differentiator soonest:
> **R-0009** (live workout logger, designed as a program-aware session driver) →
> **R-0006** (photo backend) → **R-0012** (archetype library curated from famous
> athletes' documented routines + diets, with provenance; curator: Claude,
> approver: owner) → **R-0013/R-0014** (photo → pose-estimation frame features →
> archetype → proposed program + diet, user picks a target) → **R-0027**
> (earbud-guided training: TTS voice-out + earbud-button control, no speech
> recognition in v1 — the phone stays pocketed). R-0010 (nutrition UI) and
> R-0011 (dashboard) are deferred until after the chain. Consequences: parts of
> M6 pose-estimation are pulled forward into R-0013, and real device builds
> (`flutter create .`, on-device audio testing) are pulled forward from R-0025
> for R-0027. Famous names stay internal labels; user-facing archetype names are
> abstracted (likeness/legal, see M8).

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0007 | Flutter app architecture & auth shell: register/login, JWT in secure storage, Riverpod state, configurable HTTP client, router auth-gate (no feature UI) | SPEC-0007 | Done |
| R-0008 | Onboarding flow: dismissible home prompt + multi-step wizard (body stats, goals, optional details) over `PUT /profile/me`; training history deferred (no backend field) | SPEC-0008 | Done |
| R-0009 | Live workout logger: program-aware in-gym session driver (start → add exercise via preset picker + free text → log sets → finish → `POST /workouts`); sessions list + delete; full edit deferred. The substrate R-0027 drives by voice | SPEC-0009 | Done |
| ~~R-0010~~ | ~~Nutrition logger UI (manual entry first)~~ — **superseded** by the R-0010 requirement file (M5 row below), which absorbed this scope and added energy balance. This row never had a requirement file. | — | Superseded 2026-08-25 |
| ~~R-0011~~ | ~~Dashboard: trends, current program, weekly plan~~. **Superseded** by R-0061: its main screen covers the current program and the plan, and the Progress panel covers trends | — | Superseded 2026-10-22 |
| R-0027 | Earbud-guided training: the app speaks the session (next exercise, sets, weight) via TTS; the earbud media button advances/confirms; background audio with the phone pocketed. v1 is voice-OUT only (no speech recognition). Depends on R-0009 + R-0014 | SPEC-0027 | **Regressed** (transport reverted by `6b5bb7e`; rebuilt as R-0035 — R-0057) |
| R-0035 | Earbud-guided hands-free training (**rebuild** of R-0027's reverted media-button + background-audio transport; coexists with R-0032 voice dictation). Depends on R-0009 + R-0014 | SPEC-0035 | Done — merged via PR #71 (`35318cb`) |
| R-0030 | Visual body-type picker: synthetic archetype match, no-photo onboarding path | SPEC-0030 | Done — merged on main (`4bb5053`, `ebd84c9`); accepted as-built in the R-0057 pass (PR #66) |
| R-0033 | Google Sign-In (OAuth2 auth extension) | SPEC-0033 (to be written) | Done — merged via PR #49 (`a982c46`) |
| R-0029 | Web frontend client | SPEC-0029 (to be written) | In progress — served today by the Flutter web build, deployed via PR #84 |
| R-0061 | One screen built around a calendar: the day's session with one action, panels that always close back to it, the session in progress as a focus mode, Spanish-first, a physics style. Adds a plan projection: a sequence of training days that shifts when a day is not logged | SPEC-0061 (Accepted 2026-10-25) | **Met** (qa signed off 2026-11-04, #187) — slices 1a–1f, 2a–2d, 3 (backend #171, 3a #175, 3b #177, 3c #176), 4 (= SPEC-0059 59-c1 #184, 59-c2a #185, 59-c2b #186) and 5 (#173) merged, plus the wide-layout fix (#174); the sign-off PR fixed the day's Física buttons and focus mode under the app theme and made focus mode dark. Slice 6, the shift line ("¿Hoy no puedes?"), followed in #188 |

> **Progress-photo capture** (fixed-angle prompts) was the former R-0010; it is
> **blocked on the photo-session backend (R-0006)** and re-homed onto that gate —
> it re-enters the backlog with a fresh id once R-0006 is `Done`, sequenced
> alongside the M6 photo pipeline. Note R-0006 itself is now pulled forward by
> the fast-track (it feeds photo→archetype matching, R-0013).

### M4 — Archetype prior & initial program  ·  *pulled forward (fast-track)*

Bootstrap personalization before any per-user logs exist. The archetype is the
**prior**; per-user logs drive the posterior (M5). Famous-athlete data seeds the
prior library only — it must never feed the M5 response model (genetic /
enhancement confounders).

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0012 | `ArchetypeLibrary` schema + curated seed data: documented routines **and diets** of famous bodybuilders/athletes (Mentzer, Arnold, Columbu, Yates '96, Cutler, Heath, …) with frame profile, program template, diet template, and provenance (documented vs folklore). Claude curates; owner approves each record. Names internal-only | SPEC-0012 | Done |
| R-0013 | Archetype-matching service: uploaded photo → server-side pose-estimation frame features (shoulder/hip ratio, limb proportions — pulled forward from R-0018/R-0019) → closest archetype | SPEC-0013 | Done |
| R-0014 | Generate proposed program **+ diet** from matched archetype; top-3 closest archetypes presented, user picks one; persisted in `user_programs`; backend + Flutter | SPEC-0014 | Done |

### M5 — ML inference (Phase 1, `linfa`)

Move from heuristic adjustment to learned adjustment from real logs.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0015 | Time-series log aggregation (per user, per time window) | SPEC-0015 | Done — merged via PR #70 (`d70649d`) |
| R-0016 | Response-inference model (linfa regression / trees): which inputs correlate with positive outcomes | SPEC-0016 | Backlog |
| R-0017 | Program adjustment engine: tweak volume / frequency / intensity / rest / macros; summary/adjustments endpoints + Coach card | SPEC-0017 | Done — merged via PR #73 (`9d1bea6`) |
| R-0031 | Nutrition LLM substitution (lightweight LLM feature) | SPEC-0031 (to be written) | Backlog (requirement Accepted) |
| R-0010 | Nutrition logging & energy balance — per-entry meals, measured expenditure | SPEC-0010 (to be written) | Draft — on PR #101. **Blocked:** `UNIQUE (user_id, performed_on)` (migration 00004, mandated by R-0005 AC1/AC2) caps the app at one meal per day on every path; OQ-6 is an open owner decision |
| R-0042 | Goal targets & pace tracking — the measurement half of adaptive intelligence | SPEC-0042 | Done — merged via PR #93 (`599df21`) |

### M6 — Photo pipeline & compliance

Add the visual signal and account for users who don't log consistently.
**Note:** the archetype-matching slice of pose estimation (frame features) is
pulled forward into R-0013; R-0018/R-0019 here cover the full pipeline depth
(progress tracking over time, symmetry/muscle-belly features for the M5 model).

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0018 | Pose-estimation pipeline (MediaPipe candidate; choice deferred to discussion). Frame-feature slice pulled forward into R-0013 | SPEC-0018 | Backlog |
| R-0019 | Derived photo features (shoulder-width proxy, muscle-belly visibility, symmetry) fed into the main model | SPEC-0019 | Backlog |
| R-0020 | Compliance tracking: detect logging gaps, weight model confidence accordingly | SPEC-0020 | Backlog |

### M7 — Subscription & monetization

Turn it into a SaaS.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0021 | Subscription plans + billing integration (Stripe candidate) | SPEC-0021 | Backlog |
| R-0022 | Freemium feature gating (manual logging free; adaptive AI + photo analysis paid) | SPEC-0022 | Backlog |
| R-0023 | Subscription paywall UI in Flutter | SPEC-0023 | Backlog |

### M8 — Launch readiness

Everything needed to ship to the public.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0024 | Privacy policy + health-data compliance (LATAM + GDPR-adjacent rules) | SPEC-0024 | **Draft** — requirement written 2026-09-20 against the as-built data inventory; awaiting owner acceptance. **Blocks R-0025** |
| R-0025 | App Store + Play Store accounts, metadata, screenshots | SPEC-0025 | Backlog |
| R-0026 | Production deployment: AWS *or* Azure, managed Postgres, S3/Blob, CI promotion | SPEC-0026 | Backlog |

> **Deployment state (2026-08-08).** The web app and API are live on
> **Cloudflare** — Workers static assets for the web client, Cloudflare
> Containers for the API image (PR #84; container spike #67) — with the
> database on **Neon** Postgres. Supporting infra merged: ONNX Runtime built
> into the image (#62, #65), pubspec lockfile CI guard (#82), Flutter pin fix
> 3.41.2 → 3.44.9 (#90). R-0026 remains open: its "AWS *or* Azure" wording
> predates the Cloudflare + Neon reality and needs an owner decision when M8
> becomes the focus.

### M9 — Voice assistant & automation

Voice as a first-class input: dictated logging today, reminders and
conversational intent later.

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0032 | Voice logging assistant: STT → LLM intent → auto-log; voice hub (speak button, radial action ring, preset library, anatomy chart, USDA) | SPEC-0032 | Done — shipped in slices via PRs #39, #49, #50; accepted as-built in the R-0057 pass (PR #66) |
| R-0036 | Smart missing-log reminders (split from R-0032) | SPEC-0036 (to be written) | Backlog (requirement Accepted) |
| R-0044 | Lift technique video analysis — pure geometry over a keypoint series, refusal as a first-class output | SPEC-0044 (Draft — reworked after the 2026-08-25 architect REJECT) | In progress — requirement Accepted (owner, 2026-09-11; amended 2026-11-10: pose on the phone, the video never leaves it, ADR 0002); slice A (pure core) merged in #104. SPEC-0044 to rework before its next slice |
| R-0045 | Lift biomechanics model — joint torque and variant comparison | SPEC-0045 (accepted, #122) | In progress — requirement Accepted (owner, 2026-09-11; amended 2026-09-12, 2026-10-17, and 2026-10-23 for the garust kernel, ADR 0001). Slice A, the squat solve and its four moments (#142), and slice B1, the range of balanced postures (#145), merged. Slice C (API, persistence) deferred; R-0059 is the app-facing next step. **Does not require R-0044:** posture can come from parameters instead of a camera (physics-lab RFC-002 §9) |
| R-0058 | Guided body measurement — landmark heights from the floor and dorsiflexion, checked for consistency, used by the lift model; a measuring guide linked from each exercise | SPEC-0058 (to be written) | **Draft** — 2026-10-20, awaiting owner acceptance |
| R-0059 | The squat, animated in the app — server-computed range of postures with joint moments, drawn as a side-view figure with playback and the model's caveats | SPEC-0059 (Accepted 2026-10-27, #168; amended 2026-10-28, #180) | **Met** (qa signed off 2026-11-04, #187) — 59-a (#180), 59-b (#183), 59-c1 (#184), 59-c2a (#185) and 59-c2b (#186) merged; 59-c2c dropped (owner, 2026-11-02: the log lists exercises by name). AC5 and AC6 amended to as-built |
| R-0065 | Your squat against the model, from your own video — the lifter marks joints on key frames (the video stays on the phone), the server fits them to the lifter, fills the motion and compares each joint's peak moment with the model's minimum for the same body, load and depth | SPEC-0065 (to be written) | **Accepted** — 2026-11-13 (owner); SPEC-0065 next |
| R-0066 | Exercise model library — every exercise on the garust kernel, with free weight, cable, guided rail and lever/cam loads; one endpoint for all; the reels are prior art, never a source of numbers | SPEC-0066 (to be written) | **Accepted** (owner, 2026-11-21; AC4 amended) — SPEC-0066 Accepted 2026-11-21. Done: 66-0, 66-a1, 66-a2, 66-b1, 66-b2a, 66-b2b (the `/exercise-models` endpoints), 66-c (dumbbell curl, triceps pushdown on a cable). Next: SPEC-0067 (the interactive screen, owner 2026-11-30), then 66-d |
| R-0067 | The interactive exercise model — a standard body by default; body, motion and machine settings adjustable; the server recomputes on each change | SPEC-0067 (Draft, 2026-11-30) | **Accepted** (owner, 2026-11-21). Depends on R-0066. SPEC-0067 in review |
| R-0069 | The Estudio — the 3D figure (`motoreel-humano`) fitted to the lifter, layers, free camera, touch a muscle for its joint's moment, playback, VS mode; a pure Rust crate `estudio` that also records the @fisicobuenfisico reels | SPEC-0069 (Accepted 2026-12-02) | **Accepted** (owner, 2026-12-02, with §5's proposals). ADR 0003 (drawing on the device). Depends on R-0066, R-0067; QA waits for 66-d/66-e and a motoreel one-arm pose. Done: 69-a (backend: `body_lengths`, `work_j`), 69-b (`estudio/` workspace and CI job, `Respuesta`), 69-c (state, actions, effects, one figure), 69-d (the fitted, posed squat in three layers), 69-e (colour and scale, 850 N·m), 69-f1 (letters, tokens, layout), 69-f2a (the board, laid out as the mockup; the app's 1080 × 2215 canvas), 69-p (the web preview: `primlist`, `estudio-web`, a page published as an Artifact), 69-g1 (the layers animate: the skin opens and closes, the x-ray sweeps; the held camera), 69-f3 (a bigger figure, its scale fitted to the body; the pill in the app bar); 69-p2 (the preview's own fonts: no other origin requested), 69-f2b1 (the muscle card: `Accion::Elegir`, the mockup's bottom sheet, a picker in the preview), 69-f2b2 (the «Cómo se calcula» sheet from the served assumptions, measures and load; the reel's caption; a button in the preview); 69-g2a (a tap to its action: the figure picked by colour, the rows, the legend, the close buttons; the pill's second text); 69-0 merged in motoreel (#18, #19). MVP (owner, 2026-12-09): squat-only Estudio on the web; no VS, no R-0067. Next: 69-g2b (the touched group drawn), then 69-j |
| R-0070 | The Análisis view — the Estudio's machine-vision HUD: the load's vector, its lever arm at each coloured joint, total moment against the load's share, step bars and legend; the app's view-change filter and a reel style | SPEC-0070 (to be written) | **Accepted** (owner, 2026-12-04, with §5's proposals; red only while scanning, metrics in green). Depends on R-0069 (after 69-g1), R-0066; a backend slice serves F·d and d (OQ-1) |
| R-0071 | A floor guide for the stance — the floor as a grid under the Estudio's figure (foot lengths, hip breadths or a measured tile), the heels and toe angle as coordinates, and what stance width changes in the hip and knee moments, as far as the sagittal model computes it | — | **Draft** (owner's idea, 2026-12-10; after the MVP). Depends on R-0045 slice B's stance knob (not built), R-0066, R-0067, R-0069; open questions in its §6 |
| R-0037 | Conversational multi-turn voice intent | SPEC-0037 (to be written) | **Parked** — see issue #89. 35 agent PRs have re-attempted it (#97–#109 closed 2026-09-05, #112/#115–#119 closed 2026-09-10, #121/#123–#129/#132–#141/#144 closed by 2026-10-21). Do not implement: `docs/AGENT-PR-GUIDE.md` |

### M-Platform — Trainer marketplace

Two-sided platform: trainers author programs, clients follow them. Built
bottom-up (authoring first, payments last).

| Req | Capability | Spec | Status |
|-----|------------|------|--------|
| R-0038 | Periodization engines: linear, undulating (DUP), block | SPEC-0038 | Done — merged via PR #75 (`b6961de`) |
| R-0039 | Program authoring model: trainer/self-authored programs | SPEC-0039 | Done — merged via PR #76 (`39997af`) |
| R-0040 | Trainer/client roles | — | Backlog — requirement not yet written (tracked in issue #77) |
| R-0041 | Authored-program persistence + serving (API) | SPEC-0041 | Done — merged via PR #85 (`e4dc736`) |
| R-0043 | Generated-plan endpoints | SPEC-0043 (to be written) | Draft — requirement recorded via PR #88 |

## Deferred (not yet on a milestone)

Pulled from the source doc's "Open Questions / TODOs"; will be promoted to
R-files when their parent milestone is the focus.

- Barcode scan for nutrition (extension of R-0005 / R-0009)
- OAuth2 social login (extension of R-0002)
- Self-hosted VPS migration for unit-economics (Phase 2 of M8)
- GPU inference path (only if R-0016 / R-0018 demand it)
- Phase-2 ML stack: `burn` or `tch-rs` for sequential / time-series modelling
- **R-0028 — Orphan-object sweep** (deferred follow-up of R-0006, recorded in
  SPEC-0006 §5). A periodic background job reconciles the object store against
  the `photo_session_photos` table and deletes objects with no owning row — the
  *compensated orphans* left when an upload's metadata insert fails **and** the
  synchronous compensating `delete` also fails (a rare double-failure; the common
  single-failure case is handled inline by the upload handler's compensation,
  now covered by the R-0006 fault-injection tests). Kept out of R-0006's
  synchronous request-path scope by design; depends on the real S3 `ObjectStore`
  (R-0026) for production relevance — enumerating orphans differs between
  local-fs and S3 — so it naturally sequences alongside R-0026.

## Sequencing rules

- A requirement enters `Discussing` only when every requirement it depends on is
  `Done`.
- Requirement and spec ids are 4-digit and shared in spirit: `R-0001` is
  realized by `SPEC-0001` unless a requirement needs several specs.
- This file is updated by the orchestrator whenever a requirement changes state.

## Current state — 2026-10-22

The newest state comes first. The *Current focus* and *Current state —
2026-09-10* sections below are kept as history and are not current.

**A closed beta is running.** Its feedback now drives the order of the
work. R-0060 was pulled forward on 2026-10-21 for this reason. The first
desktop-browser report arrived on 2026-10-22: the onboarding wizard could
not be used on a wide window (#155).

### Merged since 2026-09-10

| PR | What |
|----|------|
| #101, #104, #110, #111, #113, #114 | All six PRs in the 2026-09-10 merge order, merged on 2026-09-12 |
| #120, #122 | Register synced with reality; SPEC-0045 accepted |
| #130 | R-0024 privacy requirement (Draft) |
| #131 | CI: both deploy workflows ship. The API deploy on `main` succeeded on 2026-10-21 |
| #142, #145 | R-0045 slice A (squat solve, four joint moments) and slice B1 (range of balanced postures) |
| #143 | `scripts/dev/test.sh`, which runs the test suites on a laptop |
| #146 | Auth: registering with a taken email says the account exists |
| #147, #148 | R-0058 and R-0059 requirements (Draft) |
| #149, #152, #153, #154 | R-0060 forgotten password: requirement, spec, implementation and a fix for the named sender |
| #150 | Rebrand to **Goose Fitness Physics**, with a goose logo replacing the sergeant chevrons |

### Open PRs

| PR | Branch → base | What |
|----|---------------|------|
| #155 | `fix/onboarding-desktop-layout` → main | Onboarding is usable on a desktop browser: a centered column, controls that follow the step, a Next button that says why it is disabled, and a birth-date picker that opens on the year grid. CI green |

### Owner-action list from 2026-09-10, re-checked

1. **`CLOUDFLARE_API_TOKEN`**: **resolved**. The secret was set on 2026-10-21 and `deploy api` ran green on `main`.
2. **`physics.goosethropic.systems`**: **resolved**. The domain answers HTTP 200.
3. **R-0010 OQ-6**: no change recorded. R-0010 is still parked.
4. **Art direction**: the **logo is resolved** by #150. #150 kept the existing brand gradient, so whether the olive palette stays is still open.
5. **iOS**: no change recorded.

### Awaiting the owner now

- Review and merge **#155**.
- Accept or amend the drafts **R-0024** (privacy) and **R-0058** (guided
  measurement). R-0059 was accepted on 2026-10-27.
- Record **R-0060** QA sign-off. The requirement file still reads
  `Accepted`, even though the implementation is merged.

### Agent PRs against R-0037, continued

19 more agent PRs re-implemented the parked R-0037: #121, #123–#129,
#132–#141 and #144. All were closed, the last on 2026-10-21. The running
total is **35**. #95, an earlier refactor, was also closed on 2026-10-21.

## Current focus

**R-0012 — Archetype library** is **Done** — the heart of the differentiator,
the third fast-track requirement, completed the eight-step loop and merged via
PR #18 (squash `600b0c7`) on 2026-06-13. A curated **six-archetype library**
(Yates/Mentzer/Arnold/Columbu/Cutler/Heath — internal research labels) where the
data *is* the deliverable: each record carries a structured **frame profile**
(numeric shoulder-to-waist ratio + banded/enum descriptors + a controlled
`StructureTag` vocab — the shape R-0013's pose estimation matches against), a
**program template**, a **diet template**, and honest **provenance** (Yates/
Mentzer `documented`; Arnold/Columbu/Cutler/Heath `reconstructed` — no fabricated
precision). It ships as an **embedded typed-Rust** library in `core::archetype`
(validated once via `OnceLock`, no DB), exposed through an **authenticated read
API** (`GET /archetypes`, `GET /archetypes/:id`); the `ArchetypeResponse` DTO
**omits `internal_name` + `provenance.sources`** so famous names and research
sources never cross the wire (likeness/legal). `seed::all` discharges the
validating constructors with the single justified `expect` (architect finding 1,
option B), guarded by the SAC2 revalidation test so an invalid record fails the
build. Architect **APPROVE** on the implementation; qa **SIGN-OFF** on AC1–AC9
(39 new tests — 29 core unit + 10 api integration; 321 passing overall).
Requirement is `Met`; `SPEC-0012` is `Implemented`. This is the **prior** R-0013
matches a photo against and R-0014 instantiates a starting plan from. The
**prior-only guardrail** (the famous data must never feed the M5 response model)
is documentation + module boundary today; making it an executable lint/test is a
deferred note carried to the first M5 requirement (see R-0015).

**R-0006 — Photo-session backend** is `Done` (PR #16): session CRUD + multipart
photo upload through the API to an **`ObjectStore` seam** (`LocalObjectStore`
now, S3 at R-0026), bytes-first/row-second/compensate, cross-user **404 never
403** — the substrate R-0013's pose estimation reads. The **fault-injecting
compensation test** (the put-fails and insert-fails branches, SPEC-0006 §2.3 /
AC10, via a stub `ObjectStore`) has since landed; the **orphan-object sweep** is
promoted to **R-0028** (Deferred), its own requirement rather than reopened
R-0006 scope. **R-0009 — Live workout
logger** is `Done` (PR #14): the live in-gym logger over the widget-independent
`SessionDriver` — the R-0027 earbud seam. **R-0008 — Onboarding flow** is `Done`
(PR #10/#11), introducing the shared `ApiException.fromDio` + `AsyncValue` shell.
**R-0007 — Flutter app shell** is `Done` (PR #6/#8 + hotfix #9). **R-0005 —
Nutrition** and **R-0004 — Workout** logs are `Done` (M2 — Logging core). With
**R-0001–R-0003** `Done`, **M1** is complete.

**The roadmap is re-sequenced onto the differentiator fast-track** (owner
decision, 2026-06-10 — see the M3 callout): live workout logger → photo backend
→ famous-athlete archetype library → photo→archetype matching + program/diet
proposal → **earbud-guided training (R-0027)**, the hands-free voice-out in-gym
experience that is the product's stated differentiator. Owner-resolved forks:
earbud v1 is **button + TTS voice-out only** (no speech recognition);
photo→archetype uses **real pose-estimation frame features** from day one;
archetype data is **Claude-curated, owner-approved**, with provenance flags and
internal-only famous names.

**R-0013 — photo→archetype matching** is **Done** — merged via PR #21 (squash
`438851a`) on 2026-06-14. An uploaded photo runs through **in-process MoveNet
Lightning** (fp32, Apache-2.0, 192 px, bundled via `include_bytes!`) using ONNX
Runtime (`ort 2.0-rc.12`); the keypoints derive a **`FrameFeatures`** (numeric
`shoulder_to_waist` ratio + optional banded clavicle/limb fields); a **weighted
nearest-neighbor** (`rank()`, weights 0.6 / 0.2 / 0.2, absent-field-skip +
renormalize, `f64::total_cmp` stable sort) over the in-memory library returns
all six archetypes ranked nearest-first at `POST /photo-sessions/:id/match`.
Wire privacy: `internal_name` / `sources` never cross the wire. Error contract:
`422 no_usable_photo`, `422 no_person_detected`, `422 degenerate_frame`, `404`
for missing/foreign sessions. Dependency-inverted `Arc<dyn PoseEstimator>` seam
mirrors R-0006's `Arc<dyn ObjectStore>` — the integration suite uses
`FakePoseEstimator`; one real-ONNX test (`pose_onnx.rs`) on a committed
public-domain fixture asserts a plausible ratio, catching silent preprocessing
regressions. Architect **APPROVE WITH NITS** (both nits fixed before PR).
QA **SIGN-OFF** AC1–AC9 (31 new tests — 11 pose unit + 11 matching unit + 8
endpoint integration + 1 real-ONNX; 355 passing overall). Requirement is `Met`;
`SPEC-0013` is `Implemented`. Deviation from spec: fp32 Lightning not fp16
Thunder — fp16 emits garbage on CPU kernels; documented in SPEC changelog.

**R-0014 — program + diet generation from matched archetype** is **Done** —
merged via PR #24 (squash `e924587`) on 2026-06-21. Mifflin-St Jeor TDEE
with goal multiplier (×0.80 LoseFat / ×1.15 BuildMuscle-GainStrength) drives
macro derivation; `GET /photo-sessions/:id/program-proposals` returns the top-3
ranked archetypes as fully instantiated `{proposals:[...]}` envelopes;
`POST /programs` chooses one (deactivate-then-insert transaction, 409 for
non-top-3); `GET /programs/me/current` and `GET /programs/me` (paginated).
Flutter: `ProgramProposalsScreen` (exclusive-expand cards, macro table, GoRouter
navigation), `ProgramDetailScreen`, `CurrentProgramCard` always visible in
`HomeShell`. 20 new core unit tests + 26 Flutter widget tests + full integration
suite (CI gate); 261 Flutter tests passing. Architect **APPROVE**; QA
**SIGN-OFF** AC1–AC11. Wire privacy: `internal_name`/`sources` never cross the
wire. Scope guard held: no ML, no earbud, no nutrition-log UI (AC11).

**Reconciled 2026-08-08 (issue #56).** Shipped since the narrative above:
R-0027's earbud transport was reverted on main (`6b5bb7e`) — the requirement is
**Regressed** — and rebuilt as **R-0035**, now **Done** (PR #71, `35318cb`).
**R-0030** (body-type picker), **R-0032** (voice assistant) and **R-0033**
(Google Sign-In) are on main; R-0030/R-0032 were accepted as-built in the
R-0057 reconciliation pass (PR #66). M5 opened with **R-0015** log aggregation
(PR #70) and **R-0017** adjustment engine + Coach card (PR #73). The trainer
platform shipped **R-0038** periodization engines (PR #75), **R-0039** program
authoring (PR #76) and **R-0041** authored-program persistence (PR #85). Draft
requirements recorded but not implemented: **R-0042** and **R-0043** (PR #88)
and **R-0037** (parked — issue #89); **R-0040** (roles) exists only as issue
#77. The web app + API run on Cloudflare with Neon Postgres (see the M8 note).
Next work is chosen by the owner from the open Draft / Accepted / Backlog rows
above.

---

## Current state — 2026-09-10

### Direction (owner decision, 2026-09-06)

**Physics is the funnel; the app is the destination; logging comes after.** The
owner's distribution is [@fisicobuenfisico](https://instagram.com/fisicobuenfisico)
— 7k followers on Spanish-language physics-of-lifting content. That audience
arrived for lift mechanics, not for a logger, so the training/physics surface
leads and nutrition + workout logging follow it.

Consequence for the register: **R-0044/R-0045 are promoted** and **R-0010 is
parked** pending two owner decisions (below). The `mecanica` crate in the
sibling `physics-lab` repo already implements the physics half with 29 passing
claims and needs no video, no ML and no login — see that repo's
`docs/RFC-002-mecanica.md`.

**Product renamed to Goose Physics** (PR #113) — display strings only. Bundle
ids, package/crate names and state keys are deliberately unchanged; the PR
records why for each.

### Open PRs

| PR | Branch → base | What |
|----|---------------|------|
| #113 | `fix/earbud-silent-asset` → main | R-0035 silent-audio asset never bundled + rename |
| #111 | `fix/migrator-rollback` → main | image rollback made the API refuse to boot |
| #110 | `R-0032-voice-defects` → main | keyword routing matched inside words |
| #114 | `ci/deploy-web` → main | web deploy + a smoke check that failed on success |
| #101 | `fix/meal-log-discoverable` → main | reachable meal logging + the R-0010 requirement |
| #104 | `R-0044-core-technique` → **#101's branch** | R-0044 slice A (core) |
| #95 | — | EarbudCoach/VoiceOutput refactor (not owner-authored) |

**Merge order:** #113 → #111 → #110 → #114 → #101 → #104.
#104 is **stacked**: retarget it to `main` while it is open, or it auto-closes
when #101's branch is deleted (this is how PR #72 was lost).

### Blocked on owner action

1. **`CLOUDFLARE_API_TOKEN`** repository secret. The repo has **zero** Actions
   secrets, which is why `deploy-api.yml` has never executed and the web build
   is still deployed by hand. Both deploy workflows need it.
2. **Attach `physics.goosethropic.systems`** to the `goosethropic-physics`
   worker — live on `workers.dev`, but the custom domain resolves to nothing.
3. **R-0010 OQ-6** — the fate of the day-level `POST /nutrition` and
   `DELETE /nutrition/:id`. R-0010 §5 routes it to SPEC-0010; every migration
   strategy reviewed so far answered it by shipping SQL instead, which §1.2
   forbids.
4. **Art direction.** The logo is a military chevron and the palette is
   olive-drab "military issue" — both match the sergeant persona the rename
   retires. Two source comments still read "Sargent AI" because they describe
   that art accurately.
5. **iOS.** CI builds an Android APK only, signed with the **debug** keystore —
   which is regenerated per runner, so two CI builds produce APKs signed by
   different keys and Android refuses to upgrade between them. iOS has no
   signing, no CI, and no Apple Developer account in evidence.

### Defects found and fixed this pass

Each was live in a requirement already marked Done:

- **R-0035** — `assets/audio/silence.mp3` was on disk but undeclared in
  `pubspec.yaml`, so it was never bundled. `setAsset` threw into a deliberate
  `catch (_)`, the foreground service was never held open, and earbud
  hands-free training has been **inert since it shipped**. (#113)
- **R-0032** — `matches_any` used substring matching, so `"start workout"`
  contains `"out"` (stop) and answered *"Standing by."*; `"repeat last set"`
  contains `"eat"` and asked for macros. The keyword parser is the shipped path
  because no LLM key is configured. (#110)
- **R-0032** — voice-seeded exercises carried no muscle group, so hands-free
  sessions were invisible to per-muscle volume. (#110)
- **infra** — sqlx defaults to `ignore_missing: false`, so rolling the API
  image back made the migrator refuse to boot, permanently. (#111)
- **CI** — `flutter-version-file` was silently ignored (`channel` won), so CI
  installed current stable instead of the pin. Every PR was red for nine days
  with an error naming the lockfile. (#113/#114, cherry-picked)
- **CI** — `deploy-api.yml`'s smoke check probed a `vars.`-interpolated host
  that is unset, so it reported failure on a successful deploy. (#114)

### Register corrections (2026-09-10)

R-0015, R-0017, R-0038, R-0039, R-0041 and R-0042 shipped but their requirement
files still read `Status: Draft`. Status lines corrected and noted in each
changelog; **no acceptance criterion was altered**.

### A standing problem: agent PRs against parked requirements

**16 PRs** have re-implemented **R-0037**, which is Parked (#97–#109 closed
2026-09-05; #112, #115–#119 closed 2026-09-10). The code was not the problem —
the requirement has no accepted spec. See [`docs/AGENT-PR-GUIDE.md`](docs/AGENT-PR-GUIDE.md)
and issue #89.
