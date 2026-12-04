pub mod bom;
pub mod geometry;
pub mod model;
pub mod planting;
pub mod renderer;
pub mod solar;
pub mod terrain;
pub mod ui;
pub mod vcs;

use crate::bom::BomReport;
use crate::geometry::{build_scene, SceneBuildOptions};
use crate::model::{BundSpec, EntityId};
use crate::planting::PlantingZoneFilter;
use crate::renderer::{CameraState, RenderSettings, WebGlRenderer};
use crate::solar::SunState;
use crate::terrain::TerrainData;
use crate::ui::bom_panel::BomPanel;
use crate::ui::calendar_panel::CalendarPanel;
use crate::ui::git_panel::GitPanel;
use crate::ui::sidebar::Sidebar;
use crate::ui::topbar::TopBar;
use crate::ui::{ActiveDrawer, ToolMode};
use crate::vcs::DesignVcs;
use dioxus::prelude::*;
use glam::Vec3;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

const MAIN_CSS: &str = include_str!("../assets/main.css");
const GIS_JSON_ASSET: Asset = asset!("/data/goose_creek_gis.json");
const AERIAL_JPG_ASSET: Asset = asset!("/assets/aerial_ortho.jpg");

async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let win = web_sys::window().ok_or("No browser window")?;
    let resp_val = wasm_bindgen_futures::JsFuture::from(win.fetch_with_str(url))
        .await
        .map_err(|e| format!("Fetch failed for {url}: {e:?}"))?;
    let resp: web_sys::Response = resp_val
        .dyn_into()
        .map_err(|_| format!("Invalid response for {url}"))?;
    if !resp.ok() {
        return Err(format!("HTTP {} fetching {url}", resp.status()));
    }
    let buf_promise = resp
        .array_buffer()
        .map_err(|e| format!("array_buffer failed: {e:?}"))?;
    let buf_val = wasm_bindgen_futures::JsFuture::from(buf_promise)
        .await
        .map_err(|e| format!("array_buffer await failed: {e:?}"))?;
    Ok(js_sys::Uint8Array::new(&buf_val).to_vec())
}

#[derive(Clone)]
struct Loaded3dAssets {
    terrain: Rc<TerrainData>,
    aerial_jpg: Rc<Vec<u8>>,
}

impl PartialEq for Loaded3dAssets {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.terrain, &other.terrain) && Rc::ptr_eq(&self.aerial_jpg, &other.aerial_jpg)
    }
}

#[derive(Clone, Copy, Debug)]
struct DragState {
    active: bool,
    button: i16,
    shift: bool,
    start_x: f32,
    start_y: f32,
    last_x: f32,
    last_y: f32,
    moved: bool,
}

impl Default for DragState {
    fn default() -> Self {
        Self {
            active: false,
            button: 0,
            shift: false,
            start_x: 0.0,
            start_y: 0.0,
            last_x: 0.0,
            last_y: 0.0,
            moved: false,
        }
    }
}

/// Lazy-loading entry point for /goose-creek-3d: fetches USGS 3DEP GIS JSON (120 KB)
/// and Esri aerial orthophoto JPEG (230 KB) on demand only when visiting the 3D lab.
#[component]
pub fn GooseCreekApp() -> Element {
    let assets = use_resource(move || async move {
        let gis_url = GIS_JSON_ASSET.to_string();
        let aerial_url = AERIAL_JPG_ASSET.to_string();
        let gis_bytes = fetch_bytes(&gis_url).await?;
        let aerial_bytes = fetch_bytes(&aerial_url).await?;
        let gis_str =
            String::from_utf8(gis_bytes).map_err(|e| format!("Invalid UTF-8 GIS JSON: {e}"))?;
        let terrain = TerrainData::from_json_str(&gis_str)?;
        Ok::<Loaded3dAssets, String>(Loaded3dAssets {
            terrain: Rc::new(terrain),
            aerial_jpg: Rc::new(aerial_bytes),
        })
    });

    let view = match &*assets.read() {
        Some(Ok(loaded)) => rsx! {
            GooseCreekLoaded {
                terrain: loaded.terrain.clone(),
                aerial_jpg: loaded.aerial_jpg.clone(),
            }
        },
        Some(Err(err)) => rsx! {
            style { "{MAIN_CSS}" }
            div {
                class: "app-shell",
                style: "display: grid; place-items: center;",
                div { class: "section-card", style: "max-width: 480px; border-color: var(--accent-red);",
                    h3 { "Failed to Load 3D Property Assets" }
                    p { "{err}" }
                }
            }
        },
        None => rsx! {
            style { "{MAIN_CSS}" }
            div {
                class: "app-shell",
                style: "display: grid; place-items: center;",
                div { class: "section-card", style: "max-width: 360px; text-align: center;",
                    h3 { style: "margin-bottom: 6px;", "Loading Goose Creek 3D…" }
                    p { class: "mono", style: "opacity: 0.72; font-size: 12px;", "Streaming USGS 3DEP DEM & aerial orthophoto" }
                }
            }
        },
    };
    view
}

#[component]
fn GooseCreekLoaded(terrain: Rc<TerrainData>, aerial_jpg: Rc<Vec<u8>>) -> Element {
    let mut vcs = use_signal(DesignVcs::initialize);
    let mut selected = use_signal(|| Option::<EntityId>::Some(EntityId::Solarium));
    let mut camera = use_signal(CameraState::overview_20_acres);
    let render_settings = use_signal(RenderSettings::default);
    let show_parcel = use_signal(|| true);
    let show_mountains = use_signal(|| true);
    let show_plants = use_signal(|| true);
    let planting_zone_filter = use_signal(|| PlantingZoneFilter::None);
    let day_of_year = use_signal(|| 172_u32); // June 21 summer solstice default
    let local_hour = use_signal(|| 14.5_f32); // 2:30 PM afternoon sun
    let tool_mode = use_signal(|| ToolMode::OrbitSelect);
    let drawer = use_signal(|| ActiveDrawer::None);
    let mut measure_pts = use_signal(|| [Option::<Vec3>::None; 2]);
    let mut gl_error = use_signal(|| Option::<String>::None);

    let renderer_ref: Rc<RefCell<Option<WebGlRenderer>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let drag_ref: Rc<RefCell<DragState>> = use_hook(|| Rc::new(RefCell::new(DragState::default())));
    let canvas_ref: Rc<RefCell<Option<web_sys::HtmlCanvasElement>>> =
        use_hook(|| Rc::new(RefCell::new(None)));

    // Compute live automated BOM whenever design changes
    let working_design = vcs.read().working_design.clone();
    let bom = BomReport::compute(&working_design);

    // Rebuild & upload 3D meshes whenever design, cutaway, overlays, plants, calendar zone, selection, or measure points change
    {
        let terrain_eff = terrain.clone();
        let renderer_eff = renderer_ref.clone();
        use_effect(move || {
            let design = vcs.read().working_design.clone();
            let opts = SceneBuildOptions {
                cutaway_mode: render_settings.read().cutaway_mode,
                show_parcel_boundary: *show_parcel.read(),
                show_regional_mountains: *show_mountains.read(),
                show_plants: *show_plants.read(),
                planting_zone_filter: *planting_zone_filter.read(),
                selected: *selected.read(),
                measure_points: *measure_pts.read(),
            };
            if let Some(ref mut r) = *renderer_eff.borrow_mut() {
                let geom = build_scene(&terrain_eff, &design, opts);
                r.upload_scene(&geom);
            }
        });
    }

    // Start requestAnimationFrame render loop once WebGL2 is mounted
    let r_mount = renderer_ref.clone();
    let c_mount = canvas_ref.clone();
    let t_mount = terrain.clone();
    let a_mount = aerial_jpg.clone();
    let alive_flag = use_hook(|| Rc::new(RefCell::new(true)));
    let alive_drop = alive_flag.clone();
    use_drop(move || {
        *alive_drop.borrow_mut() = false;
    });
    let alive_mount = alive_flag.clone();

    let on_canvas_mounted = move |_ev: MountedEvent| {
        let Some(win) = web_sys::window() else { return };
        let Some(doc) = win.document() else { return };
        let Some(el) = doc.get_element_by_id("gc3d-canvas") else { return };
        let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() else { return };
        *c_mount.borrow_mut() = Some(canvas.clone());

        let ctx_res = canvas
            .get_context("webgl2")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::WebGl2RenderingContext>().ok());

        let Some(gl_ctx) = ctx_res else {
            gl_error.set(Some("WebGL2 context unavailable in this browser.".into()));
            return;
        };

        match WebGlRenderer::new(gl_ctx, &a_mount) {
            Ok(mut renderer) => {
                let design = vcs.read().working_design.clone();
                let opts = SceneBuildOptions {
                    cutaway_mode: render_settings.read().cutaway_mode,
                    show_parcel_boundary: *show_parcel.read(),
                    show_regional_mountains: *show_mountains.read(),
                    show_plants: *show_plants.read(),
                    planting_zone_filter: *planting_zone_filter.read(),
                    selected: *selected.read(),
                    measure_points: *measure_pts.read(),
                };
                let geom = build_scene(&t_mount, &design, opts);
                renderer.upload_scene(&geom);
                *r_mount.borrow_mut() = Some(renderer);

                // 60fps requestAnimationFrame loop (stops cleanly if user navigates away)
                let r_loop = r_mount.clone();
                let c_loop = c_mount.clone();
                let alive_loop = alive_mount.clone();
                let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
                let g = f.clone();
                *g.borrow_mut() = Some(Closure::new(move || {
                    if !*alive_loop.borrow() {
                        *f.borrow_mut() = None;
                        return;
                    }
                    if let (Some(canvas), Some(ref renderer)) =
                        (c_loop.borrow().as_ref(), r_loop.borrow().as_ref())
                    {
                        let dpr = web_sys::window()
                            .map(|w| w.device_pixel_ratio())
                            .unwrap_or(1.0)
                            .clamp(1.0, 2.0);
                        let rect = canvas.get_bounding_client_rect();
                        let w = (rect.width() * dpr).round() as u32;
                        let h = (rect.height() * dpr).round() as u32;
                        if canvas.width() != w || canvas.height() != h {
                            canvas.set_width(w);
                            canvas.set_height(h);
                        }
                        let cam = *camera.read();
                        let sun = SunState::compute(*day_of_year.read(), *local_hour.read());
                        let settings = *render_settings.read();
                        renderer.render(w as i32, h as i32, &cam, &sun, &settings);
                    }
                    if let Some(w) = web_sys::window() {
                        if let Some(cb) = f.borrow().as_ref() {
                            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
                        }
                    }
                }));
                if let Some(cb) = g.borrow().as_ref() {
                    let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                };
            }
            Err(err) => {
                gl_error.set(Some(err));
            }
        }
    };

    // Pointer interaction handlers
    let drag_down = drag_ref.clone();
    let drag_move = drag_ref.clone();
    let drag_up = drag_ref.clone();
    let r_up = renderer_ref.clone();
    let c_up = canvas_ref.clone();
    let t_up = terrain.clone();

    let current_tool = *tool_mode.read();
    let canvas_class = match current_tool {
        ToolMode::OrbitSelect => "viewport-canvas",
        ToolMode::AddBund | ToolMode::Measure => "viewport-canvas tool-crosshair",
    };

    let measure_status = {
        let pts = *measure_pts.read();
        match (pts[0], pts[1]) {
            (Some(a), Some(b)) => {
                let horiz_m = ((b.x - a.x).powi(2) + (b.z - a.z).powi(2)).sqrt();
                let dy_m = b.y - a.y;
                let grade = if horiz_m > 0.1 { (dy_m / horiz_m) * 100.0 } else { 0.0 };
                Some(format!(
                    "Measure: {:.1} ft ({:.1} m) · ΔElev {:+.1} ft · Grade {:.1}%",
                    horiz_m * 3.28084,
                    horiz_m,
                    dy_m * 3.28084,
                    grade
                ))
            }
            (Some(_), None) => Some("Measure: Click a second point on the terrain...".into()),
            _ => None,
        }
    };

    rsx! {
        style { "{MAIN_CSS}" }
        div { class: "app-shell",
            canvas {
                id: "gc3d-canvas",
                class: "{canvas_class}",
                onmounted: on_canvas_mounted,
                oncontextmenu: move |e| e.prevent_default(),
                onpointerdown: move |e| {
                    let coords = e.client_coordinates();
                    let mut d = drag_down.borrow_mut();
                    d.active = true;
                    d.button = e.trigger_button().map(|b| b.into_web_code()).unwrap_or(0);
                    d.shift = e.modifiers().shift();
                    d.start_x = coords.x as f32;
                    d.start_y = coords.y as f32;
                    d.last_x = coords.x as f32;
                    d.last_y = coords.y as f32;
                    d.moved = false;
                },
                onpointermove: move |e| {
                    let coords = e.client_coordinates();
                    let mut d = drag_move.borrow_mut();
                    if !d.active {
                        return;
                    }
                    let x = coords.x as f32;
                    let y = coords.y as f32;
                    let dx = x - d.last_x;
                    let dy = y - d.last_y;
                    if (x - d.start_x).hypot(y - d.start_y) > 4.0 {
                        d.moved = true;
                    }
                    d.last_x = x;
                    d.last_y = y;

                    if d.button == 2 || d.button == 1 || d.shift {
                        camera.write().pan(dx, dy);
                    } else {
                        camera.write().orbit(dx, dy);
                    }
                },
                onpointerup: move |e| {
                    let coords = e.client_coordinates();
                    let was_click = {
                        let mut d = drag_up.borrow_mut();
                        let click = d.active && !d.moved && d.button == 0;
                        d.active = false;
                        click
                    };
                    if !was_click {
                        return;
                    }
                    let Some(canvas) = c_up.borrow().clone() else { return };
                    let rect = canvas.get_bounding_client_rect();
                    let nx = ((coords.x - rect.left()) / rect.width().max(1.0)) as f32;
                    let ny = ((coords.y - rect.top()) / rect.height().max(1.0)) as f32;
                    let aspect = (rect.width() / rect.height().max(1.0)) as f32;
                    let (orig, dir) = camera.read().screen_to_ray(nx, ny, aspect);

                    match *tool_mode.read() {
                        ToolMode::OrbitSelect => {
                            if let Some(ref r) = *r_up.borrow() {
                                if let Some(ent) = r.pick_entity(orig, dir) {
                                    selected.set(Some(ent));
                                }
                            }
                        }
                        ToolMode::AddBund => {
                            if let Some(hit) = t_up.raycast(orig, dir) {
                                let mut v = vcs.write();
                                v.working_design.prairie_bunds.enabled = true;
                                v.working_design.prairie_bunds.bunds.push(BundSpec {
                                    x: (hit.x * 10.0).round() / 10.0,
                                    z: (hit.z * 10.0).round() / 10.0,
                                    radius_m: 5.0,
                                    berm_height_m: 0.60,
                                });
                                selected.set(Some(EntityId::PrairieBunds));
                            }
                        }
                        ToolMode::Measure => {
                            if let Some(hit) = t_up.raycast(orig, dir) {
                                let mut pts = *measure_pts.read();
                                if pts[0].is_none() || pts[1].is_some() {
                                    pts = [Some(hit), None];
                                } else {
                                    pts[1] = Some(hit);
                                }
                                measure_pts.set(pts);
                            }
                        }
                    }
                },
                onwheel: move |e| {
                    e.prevent_default();
                    let delta = e.delta().strip_units().y as f32;
                    camera.write().zoom(delta);
                },
            }

            if let Some(err) = gl_error.read().as_ref() {
                div {
                    style: "position: absolute; inset: 80px; display: grid; place-items: center; z-index: 50;",
                    div { class: "section-card", style: "max-width: 480px; border-color: var(--accent-red);",
                        h3 { "WebGL2 Initialization Error" }
                        p { "{err}" }
                    }
                }
            }

            TopBar {
                vcs,
                tool_mode,
                drawer,
                render_settings,
                planting_zone_filter,
                measure_pts,
                bom: bom.clone(),
            }

            Sidebar {
                terrain: terrain.clone(),
                vcs,
                selected,
                camera,
                render_settings,
                show_parcel,
                show_mountains,
                show_plants,
                day_of_year,
                local_hour,
                bom: bom.clone(),
            }

            match *drawer.read() {
                ActiveDrawer::Bom => rsx! {
                    BomPanel {
                        bom: bom.clone(),
                        active_branch: vcs.read().active_branch.clone(),
                        drawer,
                    }
                },
                ActiveDrawer::Calendar => rsx! {
                    CalendarPanel {
                        terrain: terrain.clone(),
                        planting_zone_filter,
                        show_plants,
                        camera,
                        drawer,
                    }
                },
                ActiveDrawer::Git => rsx! {
                    GitPanel {
                        vcs,
                        drawer,
                    }
                },
                ActiveDrawer::None => rsx! {},
            }

            div { class: "status-pill",
                if let Some(ms) = measure_status {
                    span { class: "mono", "{ms}" }
                } else {
                    match current_tool {
                        ToolMode::OrbitSelect => rsx! {
                            span { "Drag: Orbit · Shift+Drag / Right-Drag: Pan · Scroll: Zoom · Click Structure: Inspect" }
                        },
                        ToolMode::AddBund => rsx! {
                            span { style: "color: #86efac;", "Add Bund Mode: Click anywhere on the 20-acre slope to drop a contour-aligned half-moon bund" }
                        },
                        ToolMode::Measure => rsx! {
                            span { style: "color: #fde047;", "Measure Mode: Click two points on the terrain for distance, Δelevation & slope %" }
                        },
                    }
                }
            }
        }
    }
}
