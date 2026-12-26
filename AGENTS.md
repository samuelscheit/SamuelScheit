<!-- BEGIN:nextjs-agent-rules -->

# This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may all differ from your training data. Read the relevant guide in `node_modules/next/dist/docs/` (resolved from this file's directory; in monorepos the `next` package may not be visible from the repo root) before writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at `node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a diff only re-creates the uncommitted change; committing it with your work keeps the tree clean.

<!-- END:nextjs-agent-rules -->

## Universal Factorization & Discovery-First Design

Before designing or adding any new primitive, state store, or abstraction:

1. **Discover what already exists** across the codebase and dependencies (e.g. `StateSlab`, `Rehydrate`, `Scroll`, `RouterState`, `AnchorSnapshot`).
2. **Compare**: If an existing primitive is close but not identical, explicitly analyze the similarities and differences rather than creating a parallel one-off.
3. **Factor to the universal root**: Look for the deeper, domain-neutral abstraction that unifies both (the universal factorization), extend or compose from that single root, and replace ad-hoc/duplicated implementations with it.


## NativeView

If `vendor/nativeview` is a link, edit and test the engine in its primary checkout. Do not initialize, switch, clean or stage the linked path. Use `python3 tools/scripts/nativeview.py` to see the release pin and local SDK. Git's submodule status command rejects symlinks. The local Cargo lock under `.cargo/nativeview-local/` follows the primary checkout. Refresh with `cargo metadata --format-version 1 >/dev/null` after dependency changes. Keep the tracked lockfile matched to the published SDK for CI.

For local setup use `python3 tools/scripts/nativeview.py link /path/to/primary` with an uninitialized submodule. To update the release pin after the SDK is published, fetch its origin/main and use `heavy edit vendor -- python3 tools/scripts/nativeview.py pin <commit>`. This commits only the Git link. CI uses the normal submodule and the tracked Cargo.lock. It checks the published revision independently of local edits.
