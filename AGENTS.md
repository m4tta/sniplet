# Agent instructions

## Boat VMs

To build, test, or run Sniplet on a boat.dev VM, see [BOAT.md](BOAT.md).

## Website

The getsniplet.app website lives in `site/`. It is static HTML with no build step. Railway
deploys it from `main` when `site/` changes. CI and nightlies skip
site-only changes.
