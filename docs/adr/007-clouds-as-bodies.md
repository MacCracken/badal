# 007 — Clouds as bodies: one formula for the picture and the game

**Status**: Accepted, 2027-01-01. The maintainer decided that clouds get no library of their own and that their density is badal's; the choices below are those of the release that built it.

## Context

kiran is to have clouds that one sees, and whose shadows cool the ground and dim a solar panel. soorat draws them on a graphics card, in f32s, with a noise in a texture. The game works out the
shadow on a processor, on machines without a card as well, with the same bits everywhere, and has no texture. badal had a flat map of the cover and ten types with a base.

## Decision

- **The formula is clamps and polynomials**, so that a shader and the library can both have it: extinction = that of the type × m(C, n), C = cover × profile(height).
- **The mean over the noise is exactly the cover.** m has an edge of the same width on both sides of n = 1 − C, which narrows where C comes near 0 or 1. So what a game sees without a noise is the average of what the picture shows,
  and not a darker or a lighter sky.
- **The profile narrows the cloud; it does not thin it out.** It multiplies the cover and not the extinction: a cumulus gets smaller towards its top, and is as dense there. It reaches 1 at some height, so the cover seen from below is the map's.
- **The light under a part cover is averaged as light, not as depth**: 1 − c + c e^−τ₀. A tenth of cover takes a tenth of the light. The mean of the depths would leave next to none.
- **The cover is read where the ray passes the middle of the cloud**, once. The exact way through a map would be a sum over its cells for a number whose model is coarser than that.
- **The extinction of a type is one number**, a published one at 0.55 µm. The shapes are drawn after the Atlas's words.
- **A map goes on as its mirror image.** That is what a card's mirrored repeat does, it has no seam, and a small map serves a long day of wind.
- **No noise of badal's own.** The caller hands it in; hisab makes it.

## Consequences

- **Positive**: one truth for both sides; a game that leaves out the noise agrees with the picture on the average; a shadow costs one look at the map.
- **Negative**: on a panel under broken clouds the light is steady at its mean, where the picture's shadows come and go. A game that wants them takes the noise too. The mean holds for a noise that is spread evenly, and the usual ones are
  not: whoever makes the texture has to even it out.
- **Neutral**: a better profile, or water that grows with height, would come beside this one under another name ([ADR 003](003-accuracy-over-parity.md)).

## Alternatives considered

- **Renderers' usual remap**, (n − (1 − C))/C. Its mean is C/2, and its clouds get thinner as they get fewer.
- **A soft edge as wide as it can be.** Simpler by a constant, but half a cover would fill the whole sky with haze.
- **The optical depth as a sum along the ray, with the cover of every cell.** Exact for a model that is not, and many times the cost.
- **The map at its edge clear, or as its last cell.** The sky would run out of clouds, or of holes, after a map's width of wind.
- **Extinction from a water content and a droplet radius.** The same numbers by a detour: the sources give both, and the extinction they come to.
