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
    resource: ".agents/**"
    effect: deny
  - action: edit
    resource: "skills-lock.json"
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
---

Baca dan patuhi `AGENTS.md` di root repo. Mulai dari `docs/planner/STATE.md` dan `PLAN-<bagian>` yang dirujuk STATE. Kerjakan hanya bagian bertanda `▶`. Jangan mengedit berkas peran planner (`PLAN-*`, `REVIEW-*`, `PAUSE-*`) atau berkas terlindungi; tulis `REPORT-<bagian>.md`, lalu set STATE ke `actor: fixer, phase: verify` di akhir.
