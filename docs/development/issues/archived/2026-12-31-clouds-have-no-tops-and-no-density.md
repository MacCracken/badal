# Clouds have no tops, and no density at a point

**Status:** ✅ **CLOSED in 2.3.0** (2027-01-01); what came of each point is at the end. The maintainer decided on 2026-12-31 that volumetric
clouds get no library of their own; this is badal's part.
**Placement:** `src/cloud.cyr`, `src/soorat.cyr`.
**Discovered:** 2026-12-31, from kiran, while planning clouds that one sees.
**Severity:** Low. Nothing is wrong, and nothing waits for it today.
**Affects:** badal 2.2.0.
**Needed by:** kiran 2.8.0 (the sky and visible weather), and soorat, which draws the clouds.

## Summary

badal says which cloud there is (ten types), where its base lies, and how much of the sky it covers, as a seeded map. To draw it as a body, or to
say how dark its shadow is, one also needs to know how high it reaches and how dense it is inside.

| What | Today |
|---|---|
| Base of a type | `badal_cloud_type_typical_base_range` |
| Top of a type | none; `badal_cloud_field_single_layer` takes the thickness from the caller |
| Optical depth | 5 times the coverage, for every type. A thundercloud is as thin as a cirrus |
| Cover from place to place | `badal_cloud_coverage_map_from_noise`, flat |
| Density at a point | none |

## Why here and not in the renderer

The game needs the same clouds as the picture: a shadow cools the ground and dims a solar panel, and has to do so with the same bits on every
machine, also on one without a graphics card.

## What would do

1. **How thick a type usually is**, as a range, beside that of its base.
2. **How a type is filled from its base to its top**: flat and even for a stratus, round with a flat base for a cumulus, an anvil for a
   cumulonimbus. A function of the type and the share of the height, from 0 to 1.
3. **Density at a point**, in numbers of physics: the extinction (1/m), from the map, the type, the height and a small-scale noise that the caller
   hands in. So the renderer can take the noise from a texture, and the game can leave it out.
4. **The optical depth of a column**, for shadows: what the light of the sun passes on its way to a place. Its direct part then falls by
   Beer-Lambert, in place of the 5 times the coverage.
5. **The map moves with the wind**: an offset in metres, so that nobody has to build it anew in every frame.

Where the numbers may come from: the WMO's International Cloud Atlas for the types, and published liquid water contents and droplet radii for
the extinction, 3 LWC / (2 ρ r). These are leads, not citations: none of them has been read for this request.

**What it must not do:** change the bits of the map from a seed.

## What came of it

The model, its sources and its table are in [math.md](../../../architecture/math.md#clouds-as-bodies-density-and-shadow), the choices in
[ADR 007](../../../adr/007-clouds-as-bodies.md), and the recipe in the [bridges guide](../../../guides/bridges.md#clouds-in-the-sky-and-on-the-ground-kiran-soorat).

1. `badal_cloud_type_typical_thickness_range(type)`, in metres.
2. `badal_cloud_type_profile(type, height_share)`, 0 to 1.
3. `badal_cloud_extinction(type, cover, height_share, noise)` in 1/m. Without a noise `badal_cloud_mean_extinction`, which is exactly the mean over an evenly
   spread one. `badal_cloud_type_extinction(type)` is the extinction inside the cloud.
4. `badal_cloud_optical_depth(type, thickness, cover, zenith)`, and for a place under a map and a sun anywhere in the sky `badal_cloud_layer_optical_depth`.
5. `badal_cloud_coverage_map_at(map, x, z, drift_x, drift_z)`: the drift in metres is the caller's, and the map has no edge.

The maps from a seed have the bits that they had. The leads were followed: the thicknesses are the Atlas's where it has any, and the extinctions are published ones at
0.55 µm, so that no 3 LWC/(2 ρ r) had to be worked out.
