use dioxus::prelude::*;
use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BgPattern {
    HexSeal,
    HexToTri,
    SeedLattice,
    PetalLace,
    OctaBloom,
    LogVortex,
}

impl BgPattern {
    // Strictly alternated: filled/circle patterns (HexSeal, SeedLattice, LogVortex)
    // interleaved with line/petal tessellations (PetalLace, HexToTri, OctaBloom)
    // so no two line-based or circle-based patterns ever appear back-to-back.
    const ALL: [BgPattern; 6] = [
        BgPattern::HexSeal,
        BgPattern::PetalLace,
        BgPattern::SeedLattice,
        BgPattern::HexToTri,
        BgPattern::LogVortex,
        BgPattern::OctaBloom,
    ];
}

fn ease_in_out_cubic(x: f64) -> f64 {
    let t = x.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Deterministic artisanal favrile glass mottle per tile cell `(c, r)` in [-1.0, +1.0].
fn tile_hash(c: i32, r: i32) -> f64 {
    let mut x = (c.wrapping_mul(374761393)).wrapping_add(r.wrapping_mul(668265263)) as u32;
    x = (x ^ (x >> 13)).wrapping_mul(1274126177);
    x ^= x >> 16;
    ((x & 0xffff) as f64 / 32768.0) - 1.0
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn lerp_rgb(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

/// Procedural Art Nouveau Tiffany Stained-Glass Engineering Mosaic color sampler!
/// Given normalized viewport coordinates `(u, v)` in `[0, 1]` and mural index `0..4`,
/// returns an artisanal stained-glass RGB color forming a subtle mosaic of great feats of engineering:
///   0: Orbital Rocket Launch (cobalt zenith, silver fuselage, golden-vermilion exhaust plume, sage foothills)
///   1: Nuclear Reactor & Twin Hyperbolic Cooling Towers (Cherenkov cyan core, opal ochre towers, pearl plumes)
///   2: Deep-Sea Offshore Derrick (Mucha apricot sunset, oxidized bronze/vermilion steel lattice, peacock sea)
///   3: Suspension Bridge & Hydro Arch (vermilion towers & catenary cables over turquoise river & golden sky)
fn engineering_mosaic_rgb(u: f64, v: f64, mural: usize, dark: bool) -> [f64; 3] {
    match mural % 4 {
        // 0: Orbital Rocket Launch
        0 => {
            // Sky gradient: Tiffany cobalt-indigo zenith -> sunlit warm gold horizon
            let sky = lerp_rgb([46.0, 92.0, 148.0], [218.0, 178.0, 112.0], (v * 1.15).powf(1.3));
            let mut col = sky;

            // Art Nouveau foothills at lower corners
            let hill_y = 0.80 - 0.08 * ((u - 0.5) * 2.2).abs().min(1.0);
            if v > hill_y {
                col = lerp_rgb([56.0, 128.0, 102.0], [34.0, 88.0, 74.0], (v - hill_y) * 4.5);
            }

            // Rocket fuselage rising vertically near u = 0.72, v in 0.16..0.56
            let rx = (u - 0.72).abs();
            let nose_w = if v < 0.24 { ((v - 0.14) / 0.10).clamp(0.0, 1.0) * 0.042 } else { 0.042 };
            if v > 0.14 && v < 0.58 && rx < nose_w {
                col = if dark { [226.0, 222.0, 210.0] } else { [186.0, 192.0, 196.0] };
                // Vermilion booster stripe
                if v > 0.44 && v < 0.52 {
                    col = [212.0, 86.0, 56.0];
                }
            }
            // Swept fins
            if v >= 0.48 && v < 0.59 && rx >= 0.038 && rx < 0.085 * ((v - 0.46) / 0.13) {
                col = [196.0, 82.0, 54.0];
            }

            // Blazing Mucha amber-gold & vermilion exhaust plume expanding below rocket
            if v >= 0.56 {
                let dv = (v - 0.56) / 0.44;
                let plume_w = 0.04 + dv * 0.24;
                let d_plume = (u - 0.72).abs() / plume_w;
                if d_plume < 1.25 {
                    let heat = (1.0 - d_plume / 1.25).powf(1.4);
                    let flame = lerp_rgb([214.0, 96.0, 54.0], [244.0, 206.0, 114.0], (1.0 - dv * 0.65).clamp(0.0, 1.0));
                    col = lerp_rgb(col, flame, heat * 0.92);
                }
            }
            col
        }

        // 1: Nuclear Reactor & Twin Hyperbolic Cooling Towers
        1 => {
            let mut col = lerp_rgb([54.0, 108.0, 132.0], [216.0, 192.0, 144.0], v * 0.95);

            // Rising sunlit pearl steam plumes above towers
            for tx in [0.24_f64, 0.76_f64] {
                let d_steam = ((u - tx) * 0.85).hypot((v - 0.22) * 1.4);
                if d_steam < 0.22 {
                    let s = (1.0 - d_steam / 0.22).powf(1.5);
                    col = lerp_rgb(col, [238.0, 232.0, 214.0], s * 0.7);
                }
            }

            // Twin hyperbolic cooling towers (x = 0.24 and x = 0.76, v in 0.36..0.88)
            for tx in [0.24_f64, 0.76_f64] {
                if v > 0.36 && v < 0.88 {
                    let y_rel = (v - 0.54) / 0.34;
                    let half_w = 0.068 * (1.0 + 0.78 * y_rel * y_rel).sqrt();
                    if (u - tx).abs() < half_w {
                        let shade = 0.5 + 0.5 * ((u - tx) / half_w);
                        col = lerp_rgb([178.0, 146.0, 96.0], [112.0, 94.0, 74.0], shade);
                    }
                }
            }

            // Central luminous Cherenkov-cyan reactor dome & glow (u = 0.50, v = 0.66)
            let d_core = (u - 0.50).hypot((v - 0.64) * 1.15);
            if d_core < 0.28 {
                let glow = (1.0 - d_core / 0.28).powf(1.4);
                col = lerp_rgb(col, [48.0, 198.0, 192.0], glow * 0.92);
            }
            if v > 0.86 {
                col = lerp_rgb(col, [42.0, 102.0, 84.0], 0.75);
            }
            col
        }

        // 2: Deep-Sea Offshore Derrick
        2 => {
            let mut col = if v < 0.58 {
                // Warm Mucha apricot & dusty rose sunset above ocean horizon
                lerp_rgb([64.0, 106.0, 136.0], [228.0, 152.0, 108.0], (v / 0.58).powf(1.25))
            } else {
                // Deep Tiffany peacock-teal & cobalt ocean waves
                let wave = 0.5 + 0.5 * (u * 14.0 + v * 10.0).sin();
                lerp_rgb([26.0, 108.0, 118.0], [34.0, 74.0, 124.0], wave * 0.65 + (v - 0.58) * 0.8)
            };

            // Sun halo behind horizon
            let d_sun = (u - 0.28).hypot((v - 0.46) * 1.1);
            if d_sun < 0.20 {
                let g = (1.0 - d_sun / 0.20).powf(1.4);
                col = lerp_rgb(col, [244.0, 204.0, 118.0], g * 0.78);
            }

            // Offshore derrick platform & tapered lattice tower (u = 0.66)
            let dx = (u - 0.66).abs();
            // Horizontal deck at v in 0.50..0.58
            if v > 0.50 && v < 0.58 && dx < 0.16 {
                col = [188.0, 96.0, 56.0];
            }
            // Support legs down into deep sea
            if v >= 0.58 && v < 0.96 && ((u - 0.54).abs() < 0.022 || (u - 0.78).abs() < 0.022) {
                col = [132.0, 78.0, 52.0];
            }
            // Tapered drilling derrick spire rising from v = 0.50 up to v = 0.16
            if v > 0.16 && v <= 0.50 {
                let tower_w = 0.014 + ((v - 0.16) / 0.34) * 0.068;
                if dx < tower_w {
                    col = lerp_rgb([204.0, 88.0, 54.0], [164.0, 118.0, 62.0], (v - 0.16) / 0.34);
                }
            }
            col
        }

        // 3: Suspension Bridge & Hydro Arch
        _ => {
            let mut col = if v < 0.66 {
                lerp_rgb([62.0, 126.0, 134.0], [234.0, 194.0, 128.0], (v / 0.66).powf(1.2))
            } else {
                lerp_rgb([36.0, 134.0, 128.0], [28.0, 86.0, 108.0], (v - 0.66) / 0.34)
            };

            // Sweeping catenary suspension cable between towers at u=0.25 and u=0.75
            let cat_y = if u < 0.25 {
                0.24 + ((0.25 - u) / 0.25).powi(2) * 0.34
            } else if u > 0.75 {
                0.24 + ((u - 0.75) / 0.25).powi(2) * 0.34
            } else {
                0.56 - ((u - 0.50) / 0.25).powi(2) * 0.32
            };
            if (v - cat_y).abs() < 0.026 {
                col = [208.0, 84.0, 52.0];
            }
            // Bridge deck at v in 0.56..0.61
            if v > 0.56 && v < 0.61 {
                col = [184.0, 88.0, 56.0];
            }
            // Twin monumental bridge towers
            if v > 0.20 && v < 0.86 && ((u - 0.25).abs() < 0.032 || (u - 0.75).abs() < 0.032) {
                col = [206.0, 82.0, 50.0];
            }
            col
        }
    }
}

/// Sample blended Tiffany stained-glass color across slow mural transitions + per-cell favrile mottle.
fn tiffany_cell_rgba(
    u: f64,
    v: f64,
    t: f64,
    cell_c: i32,
    cell_r: i32,
    dark: bool,
    alpha_base: f64,
) -> (String, String) {
    let mural_dur = 22.0;
    let m_pos = t / mural_dur;
    let m0 = (m_pos.floor() as usize) % 4;
    let m1 = (m0 + 1) % 4;
    let frac = m_pos.fract();
    let blend = if frac > 0.80 {
        ease_in_out_cubic((frac - 0.80) / 0.20)
    } else {
        0.0
    };

    let c0 = engineering_mosaic_rgb(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), m0, dark);
    let c1 = engineering_mosaic_rgb(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), m1, dark);
    let mut rgb = lerp_rgb(c0, c1, blend);

    // Artisanal Tiffany favrile glass per-tile luminescence & warm/cool iridescence variation
    let h1 = tile_hash(cell_c, cell_r);
    let h2 = tile_hash(cell_c.wrapping_add(17), cell_r.wrapping_sub(31));
    let jitter = h1 * 18.0;
    rgb[0] = (rgb[0] + jitter + h2 * 8.0).clamp(0.0, 255.0);
    rgb[1] = (rgb[1] + jitter - h2 * 4.0).clamp(0.0, 255.0);
    rgb[2] = (rgb[2] + jitter - h2 * 8.0).clamp(0.0, 255.0);

    let alpha = (alpha_base * (0.88 + 0.22 * (h1 * 0.5 + 0.5))).clamp(0.03, 0.34);
    let fill = format!(
        "rgba({:.0},{:.0},{:.0},{:.3})",
        rgb[0], rgb[1], rgb[2], alpha
    );
    let came = if dark {
        format!("rgba(240,232,216,{:.3})", alpha * 0.36)
    } else {
        format!("rgba(28,36,34,{:.3})", alpha * 0.34)
    };
    (fill, came)
}

struct BgCycleState {
    dark: bool,
    seen_clicks: u64,
    pending_clicks: u64,
    current_idx: usize,
    from_idx: Option<usize>,
    fade_start_s: f64,
    fade_dur_s: f64,
    last_switch_s: f64,
    initialized: bool,
}

impl Default for BgCycleState {
    fn default() -> Self {
        Self {
            dark: false,
            seen_clicks: 0,
            pending_clicks: 0,
            current_idx: 0,
            from_idx: None,
            fade_start_s: 0.0,
            fade_dur_s: 0.75,
            last_switch_s: 0.0,
            initialized: false,
        }
    }
}

/// 100% Pure Rust automatic-cycling + click-to-advance full-viewport Tiffany Stained-Glass
/// Engineering Mosaic rendered through 6 exact-tolerance @beesandbombs geometric fields.
#[component]
pub fn PanningHexBackground(dark: bool, #[props(default = 0)] advance_clicks: u64) -> Element {
    let cycle_ref = use_hook(|| Rc::new(RefCell::new(BgCycleState::default())));
    {
        let mut st = cycle_ref.borrow_mut();
        st.dark = dark;
        if advance_clicks > st.seen_clicks {
            st.pending_clicks += advance_clicks - st.seen_clicks;
            st.seen_clicks = advance_clicks;
        }
    }

    let canvas_ref = use_hook(|| Rc::new(RefCell::new(Option::<web_sys::HtmlCanvasElement>::None)));
    let alive = use_hook(|| Rc::new(RefCell::new(true)));

    let alive_drop = alive.clone();
    use_drop(move || {
        *alive_drop.borrow_mut() = false;
    });

    let cy_mount = cycle_ref.clone();
    let cv_mount = canvas_ref.clone();
    let al_mount = alive.clone();

    let on_mounted = move |_ev: MountedEvent| {
        let Some(win) = web_sys::window() else { return };
        let Some(doc) = win.document() else { return };
        let Some(el) = doc.get_element_by_id("bees-panning-bg") else { return };
        let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() else { return };
        *cv_mount.borrow_mut() = Some(canvas.clone());

        let ctx_opt = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok());
        let Some(ctx) = ctx_opt else { return };

        let cy_loop = cy_mount.clone();
        let cv_loop = cv_mount.clone();
        let al_loop = al_mount.clone();

        let raf: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let raf_init = raf.clone();

        *raf_init.borrow_mut() = Some(Closure::new(move || {
            if !*al_loop.borrow() {
                *raf.borrow_mut() = None;
                return;
            }
            if let Some(canvas) = cv_loop.borrow().as_ref() {
                let win = web_sys::window();
                let dpr = win
                    .as_ref()
                    .map(|w| w.device_pixel_ratio())
                    .unwrap_or(1.0)
                    .clamp(1.0, 1.5);
                let rect = canvas.get_bounding_client_rect();
                let w = rect.width().max(10.0);
                let h = rect.height().max(10.0);
                let pw = (w * dpr).round() as u32;
                let ph = (h * dpr).round() as u32;
                if canvas.width() != pw || canvas.height() != ph {
                    canvas.set_width(pw);
                    canvas.set_height(ph);
                }
                let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

                let now_ms = win
                    .as_ref()
                    .and_then(|w| w.performance())
                    .map(|p| p.now())
                    .unwrap_or(0.0);
                let t = now_ms * 0.001;

                let (dark_now, cur_idx, from_idx, blend) = {
                    let mut st = cy_loop.borrow_mut();
                    if !st.initialized {
                        st.initialized = true;
                        st.last_switch_s = t;
                    }

                    // Manual click advance: crisp 0.75s crossfade & reset 18s auto timer
                    if st.pending_clicks > 0 {
                        let steps = st.pending_clicks as usize;
                        st.pending_clicks = 0;
                        st.from_idx = Some(st.current_idx);
                        st.current_idx = (st.current_idx + steps) % BgPattern::ALL.len();
                        st.fade_start_s = t;
                        st.fade_dur_s = 0.75;
                        st.last_switch_s = t;
                    } else if t - st.last_switch_s >= 18.0 {
                        // Automatic slow cycle every 18s with silky 3.0s crossfade
                        st.from_idx = Some(st.current_idx);
                        st.current_idx = (st.current_idx + 1) % BgPattern::ALL.len();
                        st.fade_start_s = t;
                        st.fade_dur_s = 3.0;
                        st.last_switch_s = t;
                    }

                    let b = if st.from_idx.is_some() {
                        let p = ((t - st.fade_start_s) / st.fade_dur_s).clamp(0.0, 1.0);
                        if p >= 1.0 {
                            st.from_idx = None;
                            1.0
                        } else {
                            ease_in_out_cubic(p)
                        }
                    } else {
                        1.0
                    };
                    (st.dark, st.current_idx, st.from_idx, b)
                };

                ctx.clear_rect(0.0, 0.0, w, h);

                if let Some(prev) = from_idx {
                    ctx.set_global_alpha(1.0 - blend);
                    render_pattern(&ctx, BgPattern::ALL[prev], w, h, t, dark_now);
                    ctx.set_global_alpha(blend);
                    render_pattern(&ctx, BgPattern::ALL[cur_idx], w, h, t, dark_now);
                    ctx.set_global_alpha(1.0);
                } else {
                    ctx.set_global_alpha(1.0);
                    render_pattern(&ctx, BgPattern::ALL[cur_idx], w, h, t, dark_now);
                }
            }

            if let Some(w) = web_sys::window() {
                if let Some(cb) = raf.borrow().as_ref() {
                    let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            }
        }));

        if let Some(cb) = raf_init.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    };

    rsx! {
        canvas {
            id: "bees-panning-bg",
            class: "bg-hex-canvas",
            onmounted: on_mounted,
        }
    }
}

fn render_pattern(
    ctx: &web_sys::CanvasRenderingContext2d,
    pat: BgPattern,
    w: f64,
    h: f64,
    t: f64,
    dark: bool,
) {
    match pat {
        BgPattern::HexSeal => draw_hex_seal(ctx, w, h, t, dark),
        BgPattern::HexToTri => draw_hex_to_tri(ctx, w, h, t, dark),
        BgPattern::SeedLattice => draw_seed_lattice(ctx, w, h, t, dark),
        BgPattern::PetalLace => draw_petal_lace(ctx, w, h, t, dark),
        BgPattern::OctaBloom => draw_octa_bloom(ctx, w, h, t, dark),
        BgPattern::LogVortex => draw_log_vortex(ctx, w, h, t, dark),
    }
}

/// 01 · Exact-Tolerance Hexagons <-> Solomon's Seal Trihexagonal Tiffany Mosaic
fn draw_hex_seal(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let dx = 82.0;
    let dy = dx * 3.0_f64.sqrt() * 0.5;
    let r_exact = dx * 0.5;

    let pan_x = (t * 7.5).rem_euclid(dx);
    let pan_y = (t * 4.3).rem_euclid(dy * 2.0);
    let cell_shift_x = (t * 7.5 / dx).floor() as i32;
    let cell_shift_y = (t * 4.3 / (dy * 2.0)).floor() as i32 * 2;

    let cols = (w / dx).ceil() as i32 + 4;
    let rows = (h / dy).ceil() as i32 + 4;
    let alpha_base = if dark { 0.16 } else { 0.19 };

    ctx.set_line_width(0.65);

    for row in -2..rows {
        let shift = if row.rem_euclid(2) == 1 { dx * 0.5 } else { 0.0 };
        for col in -2..cols {
            let x = col as f64 * dx + shift - pan_x;
            let y = row as f64 * dy - pan_y;

            let wave = ((x / w.max(1.0)) * 1.15 + (y / h.max(1.0)) * 0.25 - t * 0.15).rem_euclid(1.0);
            let tri_wave = if wave < 0.5 { wave * 2.0 } else { (1.0 - wave) * 2.0 };
            let angle = ease_in_out_cubic(tri_wave) * (PI / 6.0);

            let (fill, came) = tiffany_cell_rgba(
                x / w.max(1.0),
                y / h.max(1.0),
                t,
                col + cell_shift_x,
                row + cell_shift_y,
                dark,
                alpha_base,
            );
            ctx.set_fill_style_str(&fill);
            ctx.set_stroke_style_str(&came);

            ctx.begin_path();
            for v in 0..6 {
                let a = angle + (v as f64) * (PI / 3.0);
                let vx = x + a.cos() * r_exact;
                let vy = y + a.sin() * r_exact;
                if v == 0 {
                    ctx.move_to(vx, vy);
                } else {
                    ctx.line_to(vx, vy);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Subtle inner glass facet sheen (Tiffany favrile highlight)
            let inner_r = r_exact * 0.68;
            ctx.begin_path();
            let a0 = angle;
            let a1 = angle + PI / 3.0;
            let a2 = angle + 2.0 * PI / 3.0;
            ctx.move_to(x + a0.cos() * inner_r, y + a0.sin() * inner_r);
            ctx.line_to(x + a1.cos() * inner_r, y + a1.sin() * inner_r);
            ctx.line_to(x + a2.cos() * inner_r, y + a2.sin() * inner_r);
            ctx.stroke();
        }
    }
}

/// 02 · Hex-to-Triangle Sliding Edges painted with Tiffany Engineering Mosaic
fn draw_hex_to_tri(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let l = 40.0;
    let s3 = 3.0_f64.sqrt();
    let col_step = 1.5 * l;
    let row_step = s3 * l;

    let d_hex = 0.5 * s3 * l;
    let d_tri = l / (2.0 * s3);

    let pan_x = (t * 6.5).rem_euclid(col_step * 2.0);
    let pan_y = (t * 3.8).rem_euclid(row_step);

    let cols = (w / col_step).ceil() as i32 + 5;
    let rows = (h / row_step).ceil() as i32 + 4;
    let normals = [PI * 0.5, PI * 0.5 + TAU / 3.0, PI * 0.5 + 2.0 * TAU / 3.0];

    let cx_mid = w * 0.5;
    let cy_mid = h * 0.5;
    let max_d = cx_mid.hypot(cy_mid).max(1.0);
    let alpha_base = if dark { 0.24 } else { 0.26 };

    for col in -2..cols {
        let y_off = if col.rem_euclid(2) == 1 { row_step * 0.5 } else { 0.0 };
        for row in -2..rows {
            let x = col as f64 * col_step - pan_x;
            let y = row as f64 * row_step + y_off - pan_y;

            let dist_n = (x - cx_mid).hypot(y - cy_mid) / max_d;
            let cyc = (dist_n * 1.15 - t * 0.20).rem_euclid(1.0);
            let tri = if cyc < 0.5 { cyc * 2.0 } else { (1.0 - cyc) * 2.0 };
            let u = ease_in_out_cubic(tri);
            let dist = d_hex + (d_tri - d_hex) * u;

            let (fill, _) = tiffany_cell_rgba(x / w.max(1.0), y / h.max(1.0), t, col, row, dark, alpha_base);
            ctx.set_fill_style_str(&fill);

            let half_len = l * 0.46;
            let thickness = 2.8;
            for &ang in &normals {
                let mx = x + ang.cos() * dist;
                let my = y + ang.sin() * dist;
                ctx.save();
                let _ = ctx.translate(mx, my);
                let _ = ctx.rotate(ang + PI * 0.5);
                ctx.begin_path();
                ctx.move_to(-half_len, 0.0);
                ctx.quadratic_curve_to(0.0, -thickness, half_len, 0.0);
                ctx.quadratic_curve_to(0.0, thickness, -half_len, 0.0);
                ctx.close_path();
                ctx.fill();
                ctx.restore();
            }
        }
    }
}

/// 03 · Seed-of-Life Even-Odd Circle Lattice with Tiffany Stained-Glass Mural Wash
fn draw_seed_lattice(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let dx = 104.0;
    let dy = dx * 3.0_f64.sqrt() * 0.5;
    let pan_x = (t * 7.0).rem_euclid(dx);
    let pan_y = (t * 4.0).rem_euclid(dy * 2.0);

    let wave = 0.5 - 0.5 * (t * 0.50).cos();
    let rad = dx * (0.56 + 0.16 * ease_in_out_cubic(wave));
    let cols = (w / dx).ceil() as i32 + 4;
    let rows = (h / dy).ceil() as i32 + 4;

    // Sample 3-stop Tiffany mural gradient across viewport
    let alpha = if dark { 0.15 } else { 0.18 };
    let (c_top, _) = tiffany_cell_rgba(0.25, 0.15, t, 1, 1, dark, alpha);
    let (c_mid, _) = tiffany_cell_rgba(0.65, 0.55, t, 2, 2, dark, alpha);
    let (c_bot, came) = tiffany_cell_rgba(0.50, 0.88, t, 3, 3, dark, alpha);
    let grad = ctx.create_linear_gradient(0.0, 0.0, w, h);
    let _ = grad.add_color_stop(0.0, &c_top);
    let _ = grad.add_color_stop(0.5, &c_mid);
    let _ = grad.add_color_stop(1.0, &c_bot);
    ctx.set_fill_style_canvas_gradient(&grad);
    ctx.set_stroke_style_str(&came);
    ctx.set_line_width(0.8);

    ctx.begin_path();
    for row in -2..rows {
        let shift = if row.rem_euclid(2) == 1 { dx * 0.5 } else { 0.0 };
        for col in -2..cols {
            let x = col as f64 * dx + shift - pan_x;
            let y = row as f64 * dy - pan_y;
            ctx.move_to(x + rad, y);
            let _ = ctx.arc(x, y, rad, 0.0, TAU);
        }
    }
    ctx.fill_with_canvas_winding_rule(web_sys::CanvasWindingRule::Evenodd);
    ctx.stroke();
}

fn draw_petal(
    ctx: &web_sys::CanvasRenderingContext2d,
    x: f64,
    y: f64,
    angle: f64,
    half_len: f64,
    half_w: f64,
) {
    ctx.save();
    let _ = ctx.translate(x, y);
    let _ = ctx.rotate(angle);
    ctx.begin_path();
    ctx.move_to(-half_len, 0.0);
    ctx.quadratic_curve_to(0.0, -half_w, half_len, 0.0);
    ctx.quadratic_curve_to(0.0, half_w, -half_len, 0.0);
    ctx.close_path();
    ctx.fill();
    ctx.restore();
}

/// 04 · 6-Petal Blossom <-> Hexagonal Lace with Tiffany Mosaic Colors
fn draw_petal_lace(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let dx = 100.0;
    let dy = dx * 3.0_f64.sqrt() * 0.5;
    let pan_x = (t * 6.0).rem_euclid(dx);
    let pan_y = (t * 3.5).rem_euclid(dy * 2.0);

    let cols = (w / dx).ceil() as i32 + 4;
    let rows = (h / dy).ceil() as i32 + 4;
    let cx_mid = w * 0.5;
    let cy_mid = h * 0.5;
    let max_d = cx_mid.hypot(cy_mid).max(1.0);
    let alpha_base = if dark { 0.24 } else { 0.26 };

    for row in -2..rows {
        let shift = if row.rem_euclid(2) == 1 { dx * 0.5 } else { 0.0 };
        for col in -2..cols {
            let x = col as f64 * dx + shift - pan_x;
            let y = row as f64 * dy - pan_y;

            let dist_n = (x - cx_mid).hypot(y - cy_mid) / max_d;
            let cyc = (dist_n * 1.35 - t * 0.22).rem_euclid(1.0);
            let tri = if cyc < 0.5 { cyc * 2.0 } else { (1.0 - cyc) * 2.0 };
            let u = ease_in_out_cubic(tri);
            let vel = (tri * PI).sin();

            let (fill, _) = tiffany_cell_rgba(x / w.max(1.0), y / h.max(1.0), t, col, row, dark, alpha_base);
            let pr = dx * (0.13 + 0.23 * u);
            let plen = dx * 0.095;
            let pw = dx * 0.032;

            for k in 0..6 {
                let a = (k as f64) * (PI / 3.0);
                let px = x + a.cos() * pr;
                let py = y + a.sin() * pr;

                if vel > 0.14 {
                    let off = vel * 2.8;
                    ctx.set_fill_style_str(if dark { "rgba(222,118,84,0.14)" } else { "rgba(196,86,56,0.14)" });
                    draw_petal(ctx, px + a.cos() * off, py + a.sin() * off, a, plen, pw);
                    ctx.set_fill_style_str(if dark { "rgba(86,206,198,0.14)" } else { "rgba(32,128,120,0.14)" });
                    draw_petal(ctx, px - a.cos() * off, py - a.sin() * off, a, plen, pw);
                }
                ctx.set_fill_style_str(&fill);
                draw_petal(ctx, px, py, a, plen, pw);
            }
        }
    }
}

/// 05 · 8-Petal Blossom <-> Octagonal Rings with Tiffany Mosaic Colors
fn draw_octa_bloom(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let step = 88.0;
    let pan_x = (t * 5.8).rem_euclid(step);
    let pan_y = (t * 5.8).rem_euclid(step);

    let cols = (w / step).ceil() as i32 + 4;
    let rows = (h / step).ceil() as i32 + 4;
    let cx_mid = w * 0.5;
    let cy_mid = h * 0.5;
    let max_d = cx_mid.hypot(cy_mid).max(1.0);
    let alpha_base = if dark { 0.24 } else { 0.26 };

    for row in -2..rows {
        for col in -2..cols {
            let x = col as f64 * step - pan_x;
            let y = row as f64 * step - pan_y;

            let dist_n = (x - cx_mid).hypot(y - cy_mid) / max_d;
            let cyc = (dist_n * 1.22 - t * 0.20).rem_euclid(1.0);
            let tri = if cyc < 0.5 { cyc * 2.0 } else { (1.0 - cyc) * 2.0 };
            let u = ease_in_out_cubic(tri);
            let vel = (tri * PI).sin();

            let (fill, _) = tiffany_cell_rgba(x / w.max(1.0), y / h.max(1.0), t, col, row, dark, alpha_base);
            let pr = step * (0.14 + 0.26 * u);
            let plen = step * 0.095;
            let pw = step * 0.034;

            for k in 0..8 {
                let a = (k as f64) * (PI / 4.0) + u * (PI / 8.0);
                let px = x + a.cos() * pr;
                let py = y + a.sin() * pr;

                if vel > 0.14 {
                    let off = vel * 2.6;
                    ctx.set_fill_style_str(if dark { "rgba(226,154,78,0.14)" } else { "rgba(190,118,56,0.14)" });
                    draw_petal(ctx, px + a.cos() * off, py + a.sin() * off, a, plen, pw);
                    ctx.set_fill_style_str(if dark { "rgba(86,206,198,0.14)" } else { "rgba(32,128,120,0.14)" });
                    draw_petal(ctx, px - a.cos() * off, py - a.sin() * off, a, plen, pw);
                }
                ctx.set_fill_style_str(&fill);
                draw_petal(ctx, px, py, a, plen, pw);
            }
        }
    }
}

/// 06 · Outward-Radiating Pulsating Epicyclic Log-Polar Tunnel with Tiffany Mural Gradient
/// All orbits continuously radiate smoothly outward from the center (2-ring exact wraparound -> zero jump)
/// while each circle gently pulsates (80%-100%) and orbits a tight micro-ring on its radiating trajectory.
fn draw_log_vortex(ctx: &web_sys::CanvasRenderingContext2d, w: f64, h: f64, t: f64, dark: bool) {
    let cx = w * 0.5;
    let cy = h * 0.5;
    let max_r = cx.hypot(cy) * 1.18;

    let per_ring = 18;
    let k_step = 0.34_f64;
    // Wrap every 2 rings so staggered odd/even angular parity matches identically at wrap -> zero jump
    let zoom = (t * 0.28).rem_euclid(2.0);

    let alpha = if dark { 0.15 } else { 0.18 };
    let (c_top, _) = tiffany_cell_rgba(0.25, 0.2, t, 4, 2, dark, alpha);
    let (c_mid, _) = tiffany_cell_rgba(0.65, 0.55, t, 5, 3, dark, alpha);
    let (c_bot, came) = tiffany_cell_rgba(0.5, 0.85, t, 6, 4, dark, alpha);
    let grad = ctx.create_linear_gradient(0.0, 0.0, w, h);
    let _ = grad.add_color_stop(0.0, &c_top);
    let _ = grad.add_color_stop(0.5, &c_mid);
    let _ = grad.add_color_stop(1.0, &c_bot);
    ctx.set_fill_style_canvas_gradient(&grad);
    ctx.set_stroke_style_str(&came);
    ctx.set_line_width(0.75);

    ctx.begin_path();
    for ring in -6..22 {
        let exp_idx = ring as f64 + zoom;
        let base_r = 22.0 * (exp_idx * k_step).exp();
        if base_r < 3.0 || base_r > max_r * 1.28 {
            continue;
        }
        // Staggered ring angle offset (repeats every 2 rings matching zoom mod 2.0)
        let ring_offset = (ring as f64) * (PI / per_ring as f64);
        // Clamped compact micro-orbit radius around each radiating centerpoint
        let epicycle_r = (base_r * 0.032).min(9.0);

        for i in 0..per_ring {
            let theta = ring_offset + (i as f64 / per_ring as f64) * TAU;
            // Anchor centerpoint radiating smoothly outward from the center
            let ax = cx + theta.cos() * base_r;
            let ay = cy + theta.sin() * base_r;

            // Continuous wave phases keyed to geometric angle `theta` and continuous `exp_idx`
            // so ring k at zoom=2.0 matches ring k+2 at zoom=0.0 identically.
            let az_phase = theta * 2.0;
            let orbit_phase = t * 1.15 - exp_idx * 0.55 + az_phase;
            let pulse_phase = t * 1.45 - exp_idx * 0.70 + az_phase;

            // Micro-orbit around the radiating trajectory centerpoint
            let px = ax + orbit_phase.cos() * epicycle_r;
            let py = ay + orbit_phase.sin() * epicycle_r;

            // Gentle breathing pulsation strictly between 80% and 100% of circle size
            let pulse = 0.90 + 0.10 * pulse_phase.sin();
            let circle_r = base_r * 0.245 * pulse;

            ctx.move_to(px + circle_r, py);
            let _ = ctx.arc(px, py, circle_r, 0.0, TAU);
        }
    }
    ctx.fill_with_canvas_winding_rule(web_sys::CanvasWindingRule::Evenodd);
    ctx.stroke();
}
