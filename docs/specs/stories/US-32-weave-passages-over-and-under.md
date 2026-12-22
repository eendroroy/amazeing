# US-32. Weave passages over and under

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a puzzle maker, I want passages that cross over and under each other, so that a square or hexagon maze looks and walks like
a woven one.

- Given a flat square or hexagon grid, when I set Weave above 0 and generate, then some straight passages become bridges with a
  tunnel running under them.
- When I solve or play, then a route can go under a bridge in one step, and never turns from the bridge into the
  tunnel.
- Given thin walls, then the bridge's sides facing the tunnel are closed by wall lines; given block walls, then the
  bridge has two rails; exports show the same.
- Given a hexagon grid, then the two passages do not meet where their cells touch beside the bridge.
- Given a maze without loops, then weaving adds none and cuts nothing off.
- Given another shape or a wrapped grid, then Weave is off, and `generate --weave` says why.
- When I share its maze code, save it or keep a preset, then the weave goes with it.
- Requirements: FR-MOD-10, FR-GEN-19, FR-VIS-14, FR-CLI-10, FR-SOL-3.
