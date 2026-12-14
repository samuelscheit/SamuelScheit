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

