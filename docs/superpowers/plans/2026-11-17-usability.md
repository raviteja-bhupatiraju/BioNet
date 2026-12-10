# BioNet usability implementation plan

**Goal:** Address all eleven usability findings and make the app's next action, consequences, and recovery clear.

**Architecture:** Keep Rust/egui and existing network formats. Separate inspecting recorded time from rewinding execution. Reuse current result export and document loading for portable experiment sessions. Add explicit actions alongside canvas gestures.

**Authorization:** The user requested implementation of all findings and an additional intuitiveness review. Proceed in this session.

## Acceptance and ownership

- [x] Timeline and execution (primary): inspecting time preserves recording and engine position; explicit rewind warns about discarded data. Run labels distinguish continuous and protocol execution. Compact controls retain labels and help.
- [x] Results (results worker): save/open experiment sessions containing network and results; protect unexported results when leaving; expose network-only saving clearly. Own filemenu.rs, export.rs, docio.rs and a new session module; coordinate shared app fields with primary.
- [x] Onboarding and controls (onboarding worker): value-first welcome, clear local-profile/class-code copy, lesson reading/component help names, progressive palette, explicit parameter consequences and precise model language. Own game/ui/profile.rs, game/copy.rs, palette.rs, inspector.rs, sidedock.rs, onboarding.rs; no app.rs edits.
- [x] Keyboard construction (construction worker): explicit keyboard-accessible add/connect/select/probe workflow using existing action/port validation. Own new construction module and shortcuts.rs; provide app integration to primary without editing app.rs.
- [x] Integration and intuitiveness review (primary): audit entry points, disabled states, recovery and consistency; document findings, fixes, and limits under docs/usability.
- [x] Verification: behavioral regression tests for recording/session/construction boundaries, 736-test app suite and clippy, fresh headless scenes at small/large sizes, visual inspection and final gate approval. Native GPU capture limitation and pending broader Julia grading are documented in the verification record.

## Review focus

Cancel must retain recordings; saved sessions must reopen with matching traces and network; invalid connection types must be rejected; selecting old time must not truncate history; compact/large-text layouts must retain primary actions. Keep existing tests meaningful; update text expectations only where the intended labels changed.

No git metadata exists in this workspace. Do not commit or replace existing packaged executables until an updated build is verified.
