# AGENTS.md — AI Agent Guardrails & Repo Guide

This file lives in the repository so **any AI coding assistant on any computer** automatically follows the same project conventions and safety guardrails for `Rewdzi/TrueMouseScroll`.

## Project Overview
- **Language:** Native Rust (Edition 2021), zero external GUI framework.
- **Binaries (`Cargo.toml`):**
  - `TrueMouseScroll` (`src/main.rs`) — the main background utility (Windows, macOS, Linux).
  - `TrueMouseScrollSetup` (`src/setup.rs`) — Windows installer that embeds `dist/TrueMouseScroll.exe` via `include_bytes!`.
- **Windows build-order note:** `dist/` and `*.exe` are gitignored. On a fresh clone, build only the main app (`cargo build --locked --bin TrueMouseScroll`) or run `./packaging/build-windows.ps1` (which builds `TrueMouseScroll.exe`, copies it to `dist/`, and then builds `TrueMouseScrollSetup.exe`).

## Mandatory Safety Guardrails
1. **No spending money / no paid services:** Never subscribe to trials, paid plans, or spend money on any cloud, signing, or API service without explicit user approval.
2. **No destructive git operations:** Never force-push (`git push --force`), rewrite published `main` history, delete git tags/releases, or publish a GitHub Release (`v*` tag) without explicit user approval.
3. **Prefer PRs / branches for autonomous fixes:** When running autonomously (e.g., fixing a CI failure or Dependabot PR), push fixes to a feature branch (e.g., `autofix/<topic>`) and open a Draft PR unless the user explicitly asked to push directly to `main`.
4. **Circuit breaker:** Never loop endlessly on a failing CI check — stop after at most **2 automated fix attempts** on the same issue and ask the user.
5. **Deterministic checks first:** Always run `cargo clippy --locked --bin TrueMouseScroll -- -D warnings` and `cargo test --locked --bin TrueMouseScroll` (when Rust is available locally) before pushing.
6. **Untrusted PR isolation:** Never execute untrusted code from external fork PRs with privileged credentials or tokens, and never commit secrets, API keys, or personal credentials.
7. **Privacy invariant:** TrueMouseScroll must remain offline-first with zero telemetry or background network calls (the only optional network call is the manual **Check for updates...** button).
