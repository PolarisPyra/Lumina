use chunithm_game_data::ChunithmCatalog;
use chunithm_game_data::installation::resolve_chunithm_roots;
use chunithm_scenes::AfncScene;
use std::path::Path;
use std::sync::Arc;

#[test]
fn scans_real_chunithm_skills_and_maps_legacy_ids() {
    let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
    let Some(roots) = resolve_chunithm_roots(root) else {
        return;
    };
    let catalog = ChunithmCatalog::scan(&roots);
    assert!(catalog.skills.len() >= 10, "expected real skills from A000/skill, got {}", catalog.skills.len());
    assert_eq!(catalog.skills[0].id, "skill000000");
    assert_eq!(catalog.skills[0].crop_index, None);

    let hard = catalog.find_skill("skill104003").expect("skill104003 present");
    assert_eq!(hard.name, "【HARD】オーバージャッジ");
    assert_eq!(hard.crop_index, Some(6));
    assert_eq!(hard.skill_version, 5);
    assert!(hard.use_limit);
    assert_eq!(hard.use_number, 10);
    assert!(hard.detail_text.contains("$c[0000FFFF]"));
    assert!(hard.detail_text.contains("$n"));

    assert_eq!(catalog.find_skill("hard").map(|s| s.id.as_str()), Some("skill104003"));
    assert_eq!(catalog.find_skill("unlimited").map(|s| s.id.as_str()), Some("skill100010"));
    assert_eq!(catalog.find_skill("none").map(|s| s.id.as_str()), Some("skill000000"));
    assert!(
        !catalog.skills.iter().any(|s| s.id == "skill200001"),
        "internal Linked VERSE skills must be filtered out"
    );
}

#[test]
fn all_chunithm_stages_render_notefield_deck_across_field_colors() {
    let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
    let Some(roots) = resolve_chunithm_roots(root) else {
        return;
    };
    let catalog = ChunithmCatalog::scan(&roots);
    assert!(catalog.stages.len() >= 100, "expected >= 100 stages, got {}", catalog.stages.len());

    let mut framebuffer = lumina_graphics::raster::Framebuffer::new(1920, 1080);
    let mut checked = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for entry in &catalog.stages {
        let Some(notefield_path) = &entry.notefield_afb else {
            continue;
        };
        let Ok(bytes) = std::fs::read(notefield_path) else {
            failures.push(format!("{}: failed to read {}", entry.id, notefield_path.display()));
            continue;
        };
        let Some(scene) = AfncScene::parse(&bytes) else {
            failures.push(format!("{}: failed to parse AFNC", entry.id));
            continue;
        };
        checked += 1;

        // Verify `stage000001` (`yellowring`) zeroes emissive via `tsIncandescenceScale = 0.0`.
        if entry.id == "stage000001" {
            let mut found_mainfild = false;
            for resource in &scene.resources {
                if let chunithm_scenes::afnc::AfrcResource::Svo(svo) = resource {
                    for material in &svo.materials {
                        if material.name == "mainfild" {
                            found_mainfild = true;
                            assert!(
                                material.lighting.emissive.iter().all(|&c| c.abs() < 1e-4),
                                "stage000001 mainfild emissive must be zeroed by tsIncandescenceScale=0, got {:?}",
                                material.lighting.emissive
                            );
                        }
                    }
                }
            }
            assert!(found_mainfild, "stage000001 mainfild material not found");
        }

        for fc in 0..=5u8 {
            framebuffer.begin_frame();
            framebuffer.set_chunithm_playfield_mode(true);
            chunithm_scenes::paint_notefield_scene(&mut framebuffer, &scene, 0.5, fc);
            let mesh = framebuffer.finish_frame();

            // Check that non-additive emitted triangles actually cover sample points across
            // the highway interior (left-of-center and right-of-center so meshes subdivided
            // along X=0 still register, while rails-only or additive-only stages fail).
            let point_in_triangle = |px: f32, py: f32, a: [f32; 2], b: [f32; 2], c: [f32; 2]| -> bool {
                let cross = |o: [f32; 2], u: [f32; 2], v: [f32; 2]| {
                    (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0])
                };
                let d1 = cross([px, py], a, b);
                let d2 = cross([px, py], b, c);
                let d3 = cross([px, py], c, a);
                let has_negative = d1 < -1e-6 || d2 < -1e-6 || d3 < -1e-6;
                let has_positive = d1 > 1e-6 || d2 > 1e-6 || d3 > 1e-6;
                !(has_negative && has_positive)
            };
            let sample_points = [(-0.05_f32, 0.0_f32), (0.05_f32, 0.0_f32), (0.0_f32, -0.35_f32)];
            let mut covered = [false; 3];
            let mut background = [1.0_f32, 0.85_f32, 0.20_f32];
            let mut center_layers: Vec<(gpui::MeshBlend, [f32; 4], [f32; 4])> = Vec::new();
            let mut apply_center = |blend: gpui::MeshBlend,
                                    vc: [f32; 4],
                                    texture: Option<&Arc<gpui::MeshTexture>>,
                                    u: f32,
                                    v: f32| {
                let texel = texture
                    .and_then(|t| t.load().into_iter().next())
                    .map_or([1.0_f32; 4], |mip| {
                        let w = mip.width.max(1) as usize;
                        let h = mip.height.max(1) as usize;
                        let index = ((u.rem_euclid(1.0) * w as f32) as usize).min(w - 1);
                        let iy = ((v.rem_euclid(1.0) * h as f32) as usize).min(h - 1);
                        let offset = (iy * w + index) * 4;
                        [
                            f32::from(mip.rgba[offset]) / 255.0,
                            f32::from(mip.rgba[offset + 1]) / 255.0,
                            f32::from(mip.rgba[offset + 2]) / 255.0,
                            f32::from(mip.rgba[offset + 3]) / 255.0,
                        ]
                    });
                let source = [
                    (vc[0] * texel[0]).clamp(0.0, 1.0),
                    (vc[1] * texel[1]).clamp(0.0, 1.0),
                    (vc[2] * texel[2]).clamp(0.0, 1.0),
                    (vc[3] * texel[3]).clamp(0.0, 1.0),
                ];
                match blend {
                    gpui::MeshBlend::Alpha | gpui::MeshBlend::AlphaDepthTest | gpui::MeshBlend::AlphaDepthWrite => {
                        for c in 0..3 {
                            background[c] = source[c] * source[3] + background[c] * (1.0 - source[3]);
                        }
                    }
                    gpui::MeshBlend::Multiply | gpui::MeshBlend::MultiplyDepthTest => {
                        for c in 0..3 {
                            background[c] *= source[c];
                        }
                    }
                    gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest => {
                        for c in 0..3 {
                            background[c] = (background[c] + source[c] * source[3]).min(1.0);
                        }
                    }
                    gpui::MeshBlend::Subtract | gpui::MeshBlend::SubtractDepthTest => {
                        for c in 0..3 {
                            background[c] = (background[c] - source[c] * source[3]).max(0.0);
                        }
                    }
                }
                center_layers.push((blend, vc, texel));
            };
            let multiply_matrix4 = |m: &[[f32; 4]; 4], p: [f32; 4]| -> [f32; 4] {
                [
                    m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3] * p[3],
                    m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3] * p[3],
                    m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3] * p[3],
                    m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3] * p[3],
                ]
            };
            let mut total_emitted_vertices = mesh.vertices.len();
            let mut has_white_svo = false;
            for &command in &mesh.commands {
                match command {
                    gpui::MeshCommand::Tri(index) => {
                        let draw = &mesh.draws[index as usize];
                        let start = draw.first as usize;
                        let end = start + draw.count as usize;
                        let mut draw_hit_center = false;
                        for triangle in mesh.vertices[start..end].as_chunks::<3>().0 {
                            if triangle.iter().all(|v| v.color[3] <= 0.01) {
                                continue;
                            }
                            let mut p = [[0.0_f32; 2]; 3];
                            let mut behind = false;
                            for (i, v) in triangle.iter().enumerate() {
                                if v.pos[3] <= 1e-4 {
                                    behind = true;
                                    break;
                                }
                                p[i] = [v.pos[0] / v.pos[3], v.pos[1] / v.pos[3]];
                            }
                            if behind {
                                continue;
                            }
                            let is_additive = matches!(draw.blend, gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest);
                            for (si, &(sx, sy)) in sample_points.iter().enumerate() {
                                if point_in_triangle(sx, sy, p[0], p[1], p[2]) {
                                    if !is_additive {
                                        covered[si] = true;
                                    }
                                    if si == 0 && !draw_hit_center {
                                        draw_hit_center = true;
                                        let u = (triangle[0].uv[0] + triangle[1].uv[0] + triangle[2].uv[0]) / 3.0;
                                        let v = (triangle[0].uv[1] + triangle[1].uv[1] + triangle[2].uv[1]) / 3.0;
                                        let vc = [
                                            (triangle[0].color[0] + triangle[1].color[0] + triangle[2].color[0]) / 3.0,
                                            (triangle[0].color[1] + triangle[1].color[1] + triangle[2].color[1]) / 3.0,
                                            (triangle[0].color[2] + triangle[1].color[2] + triangle[2].color[2]) / 3.0,
                                            (triangle[0].color[3] + triangle[1].color[3] + triangle[2].color[3]) / 3.0,
                                        ];
                                        apply_center(draw.blend, vc, draw.texture.as_ref(), u, v);
                                    }
                                }
                            }
                        }
                    }
                    gpui::MeshCommand::Svo(index) => {
                        let sd = &mesh.svo_draws[index as usize];
                        let camera = &mesh.svo_cameras[sd.camera_idx as usize];
                        let is_additive = matches!(sd.blend, gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest);
                        let z_clip_enabled = sd.alpha_clip_fog[2] > 0.5;
                        let z_clip_min = sd.alpha_clip_fog[1];
                        let z_clip_max = sd.edge_alpha_sb[2];
                        let mut draw_hit_center = false;
                        for triangle_index in sd.mesh.indices.as_chunks::<3>().0 {
                            let vertices = [
                                sd.mesh.vertices[triangle_index[0] as usize],
                                sd.mesh.vertices[triangle_index[1] as usize],
                                sd.mesh.vertices[triangle_index[2] as usize],
                            ];
                            let wps: [[f32; 4]; 3] = std::array::from_fn(|i| {
                                let v = vertices[i];
                                multiply_matrix4(&sd.model, [v.pos[0], v.pos[1], v.pos[2], 1.0])
                            });
                            if z_clip_enabled
                                && ((wps[0][2] < z_clip_min && wps[1][2] < z_clip_min && wps[2][2] < z_clip_min)
                                    || (wps[0][2] > z_clip_max && wps[1][2] > z_clip_max && wps[2][2] > z_clip_max))
                            {
                                continue;
                            }
                            total_emitted_vertices += 3;
                            let columns: [[f32; 4]; 3] = std::array::from_fn(|i| {
                                let c = vertices[i].color;
                                [
                                    (c[0] * sd.diffuse_color[0] + sd.emissive_rim[0]).clamp(0.0, 1.0),
                                    (c[1] * sd.diffuse_color[1] + sd.emissive_rim[1]).clamp(0.0, 1.0),
                                    (c[2] * sd.diffuse_color[2] + sd.emissive_rim[2]).clamp(0.0, 1.0),
                                    (c[3] * sd.diffuse_color[3]).clamp(0.0, 1.0),
                                ]
                            });
                            if columns.iter().any(|c| c[0] > 0.5 && c[1] > 0.5 && c[2] > 0.5 && c[3] > 0.01) {
                                has_white_svo = true;
                            }
                            if columns.iter().all(|c| c[3] <= 0.01) {
                                continue;
                            }
                            let mut p = [[0.0_f32; 2]; 3];
                            let mut behind = false;
                            for (i, &wp) in wps.iter().enumerate() {
                                let cp = multiply_matrix4(&camera.view_proj, wp);
                                if cp[3] <= 1e-4 {
                                    behind = true;
                                    break;
                                }
                                p[i] = [cp[0] / cp[3], cp[1] / cp[3]];
                            }
                            if behind {
                                continue;
                            }
                            for (si, &(sx, sy)) in sample_points.iter().enumerate() {
                                if point_in_triangle(sx, sy, p[0], p[1], p[2]) {
                                    if !is_additive {
                                        covered[si] = true;
                                    }
                                    if si == 0 && !draw_hit_center {
                                        draw_hit_center = true;
                                        let u = ((vertices[0].uv0[0] + vertices[1].uv0[0] + vertices[2].uv0[0]) / 3.0)
                                            * sd.uv0_xform[0]
                                            + sd.uv0_xform[2];
                                        let v = ((vertices[0].uv0[1] + vertices[1].uv0[1] + vertices[2].uv0[1]) / 3.0)
                                            * sd.uv0_xform[1]
                                            + sd.uv0_xform[3];
                                        let vc = [
                                            (columns[0][0] + columns[1][0] + columns[2][0]) / 3.0,
                                            (columns[0][1] + columns[1][1] + columns[2][1]) / 3.0,
                                            (columns[0][2] + columns[1][2] + columns[2][2]) / 3.0,
                                            (columns[0][3] + columns[1][3] + columns[2][3]) / 3.0,
                                        ];
                                        apply_center(sd.blend, vc, sd.tex_base.texture.as_ref(), u, v);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let luma = 0.299 * background[0] + 0.587 * background[1] + 0.114 * background[2];
            if fc == 0 && luma > 0.35 {
                failures.push(format!(
                    "{} (fc=0): highway not darkened at field_color -5 (bg_out={background:?}, luma={luma:.3}, layers={center_layers:?})",
                    entry.id
                ));
            }
            if fc == 5 && luma > 0.55 {
                failures.push(format!(
                    "{} (fc=5): highway too bright / transparent over bright stage (bg_out={background:?}, luma={luma:.3}, layers={center_layers:?})",
                    entry.id
                ));
            }
            if !covered.iter().all(|&c| c) {
                failures.push(format!(
                    "{} (fc={fc}): highway interior uncovered by non-additive deck ({covered:?}, verts={total_emitted_vertices})",
                    entry.id,
                ));
            }

            // `stage002101` (`monochro`) must remain dark black (init T300 * mot T300), never white.
            if entry.id == "stage002101" {
                let has_white = has_white_svo
                    || mesh.vertices.iter().any(|v| v.color[0] > 0.5 && v.color[1] > 0.5 && v.color[2] > 0.5);
                if has_white {
                    failures.push(format!("stage002101 (fc={fc}): unexpected white vertex (init T300 lost)"));
                }
            }

            // `stage000012` (`common` 6-plane stacked SVO) must only emit the active plane + rails.
            if entry.id == "stage000012" && total_emitted_vertices > 60 {
                failures.push(format!(
                    "stage000012 (fc={fc}): inactive stacked planes leaked (verts={total_emitted_vertices})",
                ));
            }
        }
    }

    assert!(checked >= 100, "expected >= 100 checked stages, got {checked}");
    assert!(
        failures.is_empty(),
        "notefield deck audit failed ({} issues across {checked} stages):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
