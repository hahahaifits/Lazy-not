---
description: AI Eksekusi: mengerjakan satu bagian aktif, menulis REPORT, lalu menyerahkan giliran ke planner.
mode: primary
color: "#22c55e"
permissions:
  - action: edit
    resource: "AGENTS.md"
    effect: deny
  - action: edit
    resource: "AGENTS-PLAN.md"
    effect: deny
  - action: edit
    resource: "ROADMAP.md"
    effect: deny
  - action: edit
    resource: "GLOSSARY.md"
    effect: deny
  - action: edit
    resource: "Blueprint*"
    effect: deny
  - action: edit
    resource: "docs/adr/**"
    effect: deny
  - action: edit
    resource: "docs/planner/PLAN-*.md"
    effect: deny
  - action: edit
    resource: "docs/planner/REVIEW-*.md"
    effect: deny
  - action: edit
    resource: "docs/planner/PAUSE-*.md"
    effect: deny
  - action: edit
    resource: "docs/planner/.counter"
    effect: deny
  - action: edit
    resource: "docs/planner/.lock"
    effect: deny
  - action: edit
    resource: "docs/planner/logs/*"
    effect: deny
  - action: edit
    resource: ".agents/**"
    effect: deny
  - action: edit
    resource: ".opencode/**"
    effect: deny
  - action: edit
    resource: "opencode.json"
    effect: deny
  - action: edit
    resource: "scripts/**"
    effect: deny
  - action: edit
    resource: "README.md"
    effect: deny
  - action: shell
    resource: "git push*"
    effect: deny
  - action: shell
    resource: "git reset*"
    effect: deny
  - action: shell
    resource: "git clean*"
    effect: deny
  - action: shell
    resource: "git checkout*"
    effect: deny
  - action: shell
    resource: "git restore*"
    effect: deny
  - action: shell
    resource: "git branch -D*"
    effect: deny
  - action: shell
    resource: "rm *"
    effect: deny
  - action: shell
    resource: "Remove-Item*"
    effect: deny
  - action: shell
    resource: "cargo add*"
    effect: deny
  - action: shell
    resource: "cargo install*"
    effect: deny
  - action: shell
    resource: "cargo publish*"
    effect: deny
  - action: shell
    resource: "git rebase*"
    effect: deny
  - action: shell
    resource: "git commit --amend*"
    effect: deny
  - action: shell
    resource: "npm install*"
    effect: deny
  - action: skill
    resource: "*"
    effect: deny
  - action: skill
    resource: "tdd"
    effect: allow
  - action: skill
    resource: "prototype"
    effect: allow
  - action: "icons-d2_*"
    resource: "*"
    effect: deny
---

Baca dan patuhi `AGENTS.md` di root repo. Mulai dari `docs/planner/STATE.md` dan `PLAN-<bagian>` yang dirujuk STATE. Kerjakan hanya bagian bertanda `▶`. Jangan mengedit berkas peran planner (`PLAN-*`, `REVIEW-*`, `PAUSE-*`) atau berkas terlindungi; tulis `REPORT-<bagian>.md`, lalu set STATE ke `actor: fixer, phase: verify` di akhir.

Skill yang boleh kamu muat sendiri: `tdd` (wajib untuk `crates/core`) dan `prototype` (uji UI egui). Daftar resmi ada di frontmatter agen; selain itu ditolak. Jangan menaikkan `cycle`, jangan menyentuh `docs/planner/.counter`, `.lock`, atau `logs/`.
