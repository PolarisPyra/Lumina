# Vendored crates

Margrete uses gpui-pre 0.3.14 directly. Seven gpui-pre crates are
vendored here with five patches applied, and all seven are patched in through
`[patch.crates-io]` in the workspace `Cargo.toml`:

- `gpui-pre-0.3.14`: GPUI itself. The new types, the `Mesh` primitive and `paint_mesh`.
- `gpui-pre-wgpu-0.3.14`: the wgpu renderer (Linux, and the web). Draws meshes and inverting
  quads.
- `gpui-pre-linux-0.3.14`: Wayland and X11. Shows image cursors.
- `gpui-pre-apple-0.3.14` (Metal), `gpui-pre-windows-0.3.14` (DirectX): skip meshes.
- `gpui-pre-macos-0.3.14`, `gpui-pre-web-0.3.14`: show the arrow for an image cursor.

The patches are stacked: apply them in the order below. Each one spans several crates, and its
paths start at the crate directory (`a/gpui-pre-0.3.14/src/...`), so they apply with `patch -p1`
from `vendor/`.

## `gpui-pre-mesh.patch`

Adds retained triangle meshes, which the UMIGURI viewer draws its 3D scene with instead of
rasterizing it on the CPU. `Window::paint_mesh(bounds, Arc<MeshData>)` paints clip-space
vertices into `bounds`; each `MeshDraw` picks a shade (solid, textured nearest or bilinear, and
the viewer's anti-aliased field lines and horizontal lines), alpha or additive blending, wrap
modes and a mip cap. A `MeshTexture` holds a loader closure instead of pixels: the renderer runs
it on first use, uploads the levels and drops the decoded copy, and frees the GPU texture once
the last `Arc<MeshTexture>` is dropped, so a texture that is only hidden for a while is not
uploaded again.

- `gpui-pre-0.3.14/src/mesh.rs`: `MeshVertex`, `MeshDraw`, `MeshData`, `MeshTexture`, `MeshMip`
  and the enums.
- `gpui-pre-0.3.14/src/gpui.rs`: the module and its exports.
- `gpui-pre-0.3.14/src/scene.rs`: the `PaintMesh` primitive, `Scene::meshes` and
  `PrimitiveBatch::Meshes`, batched in draw order like every other primitive.
- `gpui-pre-0.3.14/src/window.rs`: `Window::paint_mesh`.
- `gpui-pre-wgpu-0.3.14/src/mesh.wgsl`: the mesh shader, a module of its own. It reads vertices
  from a vertex buffer and its parameters from a uniform, so it also runs on WebGL.
- `gpui-pre-wgpu-0.3.14/src/wgpu_renderer.rs`: the `mesh_alpha` and `mesh_additive` pipelines
  and their bind group layout, the texture, sampler and bind group caches, and the per-frame
  vertex and parameter buffers (`prepare_meshes`). `draw_meshes` draws each mesh clipped to its
  bounds and content mask with a scissor rectangle, at the depth of its place in the scene, so
  later opaque quads still cover it.
- `gpui-pre-apple-0.3.14/src/metal_renderer.rs`,
  `gpui-pre-windows-0.3.14/src/directx_renderer.rs`: meshes are skipped there.

## `gpui-pre-invert.patch`

Adds `gpui::invert_background()`, a quad background that sets every color channel of what is
under it to `255 - value`. The splitter's tracker needs it: MFC draws the tracker with a halftone
brush and `PATINVERT` (`docs/rendering.md` §10), and GPUI's alpha blending cannot invert.

- `gpui-pre-0.3.14/src/color.rs`: the `Invert` background tag, `invert_background()` and
  `Background::is_invert()`.
- `gpui-pre-0.3.14/src/style.rs`: the tag in the border color match.
- `gpui-pre-wgpu-0.3.14/src/shaders.wgsl`: `vs_quad` gives the tag opaque white and the simple
  (unshaped) path, so borders, corners and opacity are ignored. The tag is never an opaque
  rectangle, so the opaque prepass leaves it alone. The storage-buffer, WebGL and subpixel
  shader variants all share this code.
- `gpui-pre-wgpu-0.3.14/src/wgpu_renderer.rs`: an `invert_quads` pipeline whose blend multiplies
  the white source by `1 - destination` and keeps the destination alpha. Each quad batch is
  drawn in runs, ordinary quads with the `quads` pipeline and inverting ones with
  `invert_quads`. The Linux surface is `Bgra8Unorm`, so the blend works on the stored 8-bit
  values and the result is exact.

Only the wgpu renderer knows the tag; the Metal and DirectX renderers draw such a quad white.

## `gpui-pre-cursor-image.patch`

Adds cursors from images, which the chart views need for Margrete's own cursors and for fading
between cursors (`docs/rendering.md`, Cursors). `gpui::register_cursor_image(CursorImage)`
stores a premultiplied BGRA image with its hotspot and scale, and returns a
`CursorStyle::Image` that shows it. The size and hotspot must be multiples of the scale, which a
Wayland buffer scale requires.

- `gpui-pre-0.3.14/src/platform.rs`: `CursorStyle::Image` (left out of `CursorStyle::iter()`),
  `CursorImage`, `CursorImageId`, the registry, and `cursor_image(id)` for the platform crates.
- `gpui-pre-linux-0.3.14/src/linux/wayland/cursor.rs`: `Cursor::set_image` copies the image
  into a memfd `wl_shm` buffer and attaches it to the cursor surface with the image's buffer
  scale.
- `gpui-pre-linux-0.3.14/src/linux/wayland/client.rs`: `set_cursor_style`, pointer enter and
  the restore after `hide_cursor_until_mouse_moves` show an image through `set_image` instead of
  the cursor-shape protocol or the theme.
- `gpui-pre-linux-0.3.14/src/linux/x11/client.rs`: `create_image_cursor` makes a RENDER cursor
  from an ARGB32 picture; it is cached like the named cursors.
- `gpui-pre-linux-0.3.14/src/linux/platform.rs`, `gpui-pre-linux-0.3.14/src/linux/wayland.rs`:
  an image has no cursor name or shape (a debug build panics if one is asked for).
- `gpui-pre-macos-0.3.14/src/window.rs`, `gpui-pre-web-0.3.14/src/platform.rs`: an image shows
  the arrow. Windows already falls back to the arrow for styles it does not know.

## `gpui-pre-text-focus.patch`

Adds `Window::is_text_input_focused()`, whether the focused element took text input in the last
drawn frame. The editor's single-key shortcuts and Tab stand aside only while a text field has
the keyboard, whichever other element holds the focus.

- `gpui-pre-0.3.14/src/window.rs`: the method, read from the `focused_text_input` the window
  already tracks for the platform's text services.

## `gpui-pre-tooltip.patch`

Places a tooltip centred horizontally on the cursor and 20 px below it, clear of the cursor's
arrow, instead of hanging its top-left corner off the cursor, where it covered the controls next
to the hovered one. It flips to 8 px above the cursor when it would leave the bottom of the
window, and is clamped inside the window's left and right edges.

- `gpui-pre-0.3.14/src/window.rs`: `Window::prepaint_tooltip`.

## Regenerating

Copy the published crates and apply the patches in order:

```sh
cd vendor
for c in gpui-pre gpui-pre-wgpu gpui-pre-linux gpui-pre-macos gpui-pre-windows gpui-pre-web gpui-pre-apple; do
  rm -rf $c-0.3.14
  cp -r ~/.cargo/registry/src/index.crates.io-*/$c-0.3.14 .
  rm -f $c-0.3.14/.cargo-ok
done
for p in mesh invert cursor-image text-focus tooltip; do patch -p1 < gpui-pre-$p.patch; done
```

(`cargo fetch` with the patch lines commented out puts the crates in the registry first.)

To change a patch, make the vendored crates git repositories at the published state plus the
earlier patches, commit each patch's changes on its own, and diff with the crate directory as
prefix, for example:

```sh
git -C gpui-pre-0.3.14 diff --src-prefix=a/gpui-pre-0.3.14/ --dst-prefix=b/gpui-pre-0.3.14/ base mesh
```
