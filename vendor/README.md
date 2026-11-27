# Vendored crates

Both are patched in through `[patch.crates-io]` in the workspace `Cargo.toml`.

## `gpui-0.2.2`

GPUI 0.2.2 from crates.io with `gpui-invert.patch` applied. The patch adds
`gpui::invert_background()`, a quad background that sets every color channel of what is under
it to `255 - value`. The splitter's tracker needs it: MFC draws the tracker with a halftone
brush and `PATINVERT` (`docs/rendering.md` §10), and GPUI's alpha blending cannot invert.

- `src/color.rs`: the `Invert` background tag and `invert_background()`.
- `src/style.rs`: the tag in the border color match.
- `src/platform/blade/shaders.wgsl`: the tag gets the solid (white) color.
- `src/platform/blade/blade_renderer.rs`: an `invert_quads` pipeline whose blend multiplies a
  white source by `1 - destination` and keeps the destination alpha. Each quad batch is drawn
  in runs, ordinary quads with the `quads` pipeline and inverting ones with `invert_quads`.
  The Linux surface is `Bgra8Unorm`, so the blend works on the stored 8-bit values and the
  result is exact.

Only the Linux (Blade) renderer knows the tag; the macOS and Windows renderers would draw such
a quad white.

`gpui-cursor-image.patch` adds cursors from images, which the chart views need for Margrete's
own cursors and for fading between cursors (`docs/rendering.md`, Cursors).
`gpui::register_cursor_image(CursorImage)` stores a premultiplied BGRA image with its hotspot
and scale, and returns a `CursorStyle::Image` that shows it. The size and hotspot must be
multiples of the scale, which a Wayland buffer scale requires.

- `src/platform.rs`: `CursorStyle::Image`, `CursorImage`, `CursorImageId` and the registry.
- `src/platform/linux/wayland/cursor.rs`: `Cursor::set_image` copies the image into a memfd
  `wl_shm` buffer and attaches it to the cursor surface with the image's buffer scale.
- `src/platform/linux/wayland/client.rs`: `set_cursor_style` and pointer enter show an image
  through `set_image` instead of the cursor-shape protocol or the theme.
- `src/platform/linux/x11/client.rs`: `create_image_cursor` makes a RENDER cursor from an
  ARGB32 picture.
- `src/platform/linux/platform.rs`, `src/platform/linux/wayland.rs`: an image has no cursor
  name, like `None`.
- `src/platform/mac/platform.rs`: an image shows the arrow. Windows already falls back to the
  arrow for styles it does not know.

`gpui-taffy-f32.patch` adds explicit `f32` suffixes (`0.0_f32`, `1.0_f32`) in `src/taffy.rs` to
resolve the `float_literal_f32_fallback` future-incompatibility warnings.

`gpui-mesh.patch` adds retained triangle meshes, which the UMIGURI viewer draws its 3D scene
with instead of rasterizing it on the CPU. `Window::paint_mesh(bounds, Arc<MeshData>)` paints
clip-space vertices into `bounds`; each `MeshDraw` picks a shade (solid, textured nearest or
bilinear, and the viewer's anti-aliased field lines and horizontal lines), alpha or additive
blending, wrap modes and a mip cap. A `MeshTexture` holds a loader closure instead of pixels: the
renderer runs it on first use, uploads the levels and drops the decoded copy, and frees the GPU
texture after 5 s without a draw.

- `src/mesh.rs`: `MeshVertex`, `MeshDraw`, `MeshData`, `MeshTexture`, `MeshMip` and the enums.
- `src/gpui.rs`: the module and its exports.
- `src/scene.rs`, `src/window.rs`: the `Mesh` primitive and `paint_mesh`.
- `src/platform/blade/mesh.wgsl`, `src/platform/blade/blade_renderer.rs`: alpha and additive mesh
  pipelines, the texture cache and the draw loop.
- `src/platform/mac/metal_renderer.rs`, `src/platform/windows/directx_renderer.rs`: meshes are
  skipped there.

To regenerate, copy the published crate and apply the patches:

```sh
rm -rf vendor/gpui-0.2.2
cp -r ~/.cargo/registry/src/index.crates.io-*/gpui-0.2.2 vendor/
(cd vendor/gpui-0.2.2 && patch -p1 < ../gpui-invert.patch && patch -p1 < ../gpui-cursor-image.patch && patch -p1 < ../gpui-taffy-f32.patch && patch -p1 < ../gpui-mesh.patch)
```

(`cargo fetch` with the patch line commented out puts the crate in the registry first.)

## `xattr-0.2.3`

xattr 0.2.3 (pulled in by gpui through zed-async-tar) refers to `libc::ENOATTR`, which current
libc no longer defines for Linux. The vendored copy maps it to `ENODATA`.
