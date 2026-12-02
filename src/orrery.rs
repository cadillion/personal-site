use dioxus::prelude::*;
use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantumCircuit {
    Free,
    Grover,
    DeutschJozsa,
    Shor,
}

#[derive(Clone, Copy, Debug)]
struct BlochArrayState {
    dark: bool,
    rot_x: f64,
    rot_y: f64,
    vel_x: f64,
    vel_y: f64,
    dragging: bool,
    drag_moved: bool,
    last_x: f64,
    last_y: f64,
    pulse: f64,
    circuit: QuantumCircuit,
    circuit_start_s: f64,
    reset_clock: bool,
}

impl Default for BlochArrayState {
    fn default() -> Self {
        Self {
            dark: false,
            rot_x: -0.44,
            rot_y: 0.30,
            vel_x: 0.0,
            vel_y: 0.0,
            dragging: false,
            drag_moved: false,
            last_x: 0.0,
            last_y: 0.0,
            pulse: 0.0,
            circuit: QuantumCircuit::Free,
            circuit_start_s: 0.0,
            reset_clock: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    fn rot_x(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }

    fn rot_y(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }

    fn rot_z(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }
}

fn ease_in_out(x: f64) -> f64 {
    let t = x.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn rotate_view(p: Vec3, rx: f64, ry: f64) -> Vec3 {
    p.rot_y(ry).rot_x(rx)
}

fn project(p: Vec3, cx: f64, cy: f64, fov: f64) -> (f64, f64, f64) {
    let denom = (fov - p.z).max(40.0);
    let scale = fov / denom;
    (cx + p.x * scale, cy + p.y * scale, scale)
}

/// Returns `(bloch_angles: [(theta, phi); 8], entanglement_strength_matrix, stage_label)`
/// for a real multi-stage sample quantum circuit on 8 qubits.
fn eval_circuit(
    circuit: QuantumCircuit,
    elapsed: f64,
    pulse: f64,
) -> ([(f64, f64); 8], [[f64; 8]; 8], &'static str) {
    let mut states = [(PI * 0.5, 0.0); 8];
    let mut ent = [[0.0_f64; 8]; 8];

    match circuit {
        QuantumCircuit::Free => (states, ent, ""),

        // Grover's Search on 8 qubits targeting |10110100>
        QuantumCircuit::Grover => {
            const TARGET: [bool; 8] = [true, false, true, true, false, true, false, false];
            let cycle = 13.5;
            let u = elapsed.rem_euclid(cycle);

            let label = if u < 1.4 {
                // Stage 0: Reset to |0>^8 (North Pole)
                let e = ease_in_out(u / 1.1);
                for i in 0..8 {
                    states[i] = (lerp(PI * 0.5, 0.02, e), 0.0);
                }
                "GROVER · INIT |00000000⟩"
            } else if u < 3.2 {
                // Stage 1: H^{\otimes 8} -> |+>^8 on +X equator
                let e = ease_in_out((u - 1.4) / 1.4);
                for i in 0..8 {
                    states[i] = (lerp(0.02, PI * 0.5, e), 0.0);
                }
                "GROVER · H⊗8 → UNIFORM SUPERPOSITION"
            } else if u < 10.6 {
                // 3 Grover Iterations: Oracle phase-flip + Diffusion amplitude amplification
                let iter_t = u - 3.2;
                let iter_dur = 7.4 / 3.0;
                let iter_idx = (iter_t / iter_dur).floor().min(2.0);
                let local = (iter_t - iter_idx * iter_dur) / iter_dur;

                // Each iteration amplifies |w> closer to its target pole (0 for |0>, PI for |1>)
                let prev_amp = iter_idx / 3.0;
                let next_amp = (iter_idx + 1.0) / 3.0;

                if local < 0.45 {
                    // Oracle U_w: phase kick (Z-rotation around equator) on marked bits
                    let ph_e = ease_in_out(local / 0.45);
                    for i in 0..8 {
                        let target_theta = if TARGET[i] { PI - 0.04 } else { 0.04 };
                        let th = lerp(PI * 0.5, target_theta, prev_amp);
                        let phi = if TARGET[i] { ph_e * PI } else { ph_e * 0.15 * PI };
                        states[i] = (th, phi + pulse * 1.4);
                    }
                    // Highlight oracle entanglement among marked qubits
                    let glow = (local / 0.45 * PI).sin();
                    for i in 0..8 {
                        for j in (i + 1)..8 {
                            if TARGET[i] && TARGET[j] {
                                ent[i][j] = glow;
                            }
                        }
                    }
                    match iter_idx as usize {
                        0 => "GROVER (1/3) · ORACLE Uω PHASE FLIP",
                        1 => "GROVER (2/3) · ORACLE Uω PHASE FLIP",
                        _ => "GROVER (3/3) · ORACLE Uω PHASE FLIP",
                    }
                } else {
                    // Diffusion U_s: inversion about the mean swings polar angles toward target poles
                    let diff_e = ease_in_out((local - 0.45) / 0.55);
                    let amp = lerp(prev_amp, next_amp, diff_e);
                    for i in 0..8 {
                        let target_theta = if TARGET[i] { PI - 0.04 } else { 0.04 };
                        let th = lerp(PI * 0.5, target_theta, amp);
                        let phi = if TARGET[i] { lerp(PI, TAU, diff_e) } else { lerp(0.15 * PI, 0.0, diff_e) };
                        states[i] = (th, phi + pulse * 1.4);
                    }
                    let glow = ((local - 0.45) / 0.55 * PI).sin();
                    for i in 0..8 {
                        for j in (i + 1)..8 {
                            ent[i][j] = glow * 0.85;
                        }
                    }
                    match iter_idx as usize {
                        0 => "GROVER (1/3) · DIFFUSION Us AMPLIFY",
                        1 => "GROVER (2/3) · DIFFUSION Us AMPLIFY",
                        _ => "GROVER (3/3) · DIFFUSION Us AMPLIFY",
                    }
                }
            } else {
                // Stage 4: Measurement readout |10110100>
                for i in 0..8 {
                    let th = if TARGET[i] { PI - 0.03 } else { 0.03 };
                    states[i] = (th, (u - 10.6) * 0.4);
                }
                "GROVER · MEASURED |10110100⟩"
            };

            (states, ent, label)
        }

        // Deutsch-Jozsa on 7 query qubits (q0..q6) + 1 ancilla (q7) with balanced oracle
        QuantumCircuit::DeutschJozsa => {
            // Balanced mask: 4 of 7 inputs flipped by oracle CNOTs from ancilla q7
            const BALANCED: [bool; 7] = [true, false, true, false, true, true, false];
            let cycle = 11.5;
            let u = elapsed.rem_euclid(cycle);

            let label = if u < 1.8 {
                // Prepare |0>^7 |1> (X gate flips q7 to South Pole)
                let e = ease_in_out(u / 1.4);
                for i in 0..7 {
                    states[i] = (0.03, 0.0);
                }
                states[7] = (lerp(0.03, PI - 0.03, e), 0.0);
                "DEUTSCH–JOZSA · PREP |0000000⟩|1⟩"
            } else if u < 3.8 {
                // H^{\otimes 8}: inputs -> |+>, ancilla q7 -> |->
                let e = ease_in_out((u - 1.8) / 1.6);
                for i in 0..7 {
                    states[i] = (lerp(0.03, PI * 0.5, e), 0.0);
                }
                states[7] = (lerp(PI - 0.03, PI * 0.5, e), PI);
                "DEUTSCH–JOZSA · H⊗8 → |+⟩⊗7|−⟩"
            } else if u < 6.8 {
                // Balanced Oracle U_f: phase kickback from ancilla q7 flips balanced inputs |+> -> |->
                let e = ease_in_out((u - 3.8) / 2.4);
                let glow = (e * PI).sin();
                for i in 0..7 {
                    let phi = if BALANCED[i] { e * PI } else { 0.0 };
                    states[i] = (PI * 0.5, phi + pulse * 1.2);
                    if BALANCED[i] {
                        ent[i][7] = glow;
                    }
                }
                states[7] = (PI * 0.5, PI + (e * TAU));
                "DEUTSCH–JOZSA · ORACLE Uf PHASE KICKBACK"
            } else if u < 9.0 {
                // Final Hadamards H^{\otimes 7}: |+> -> |0>, |-> -> |1>
                let e = ease_in_out((u - 6.8) / 1.8);
                for i in 0..7 {
                    let dest_th = if BALANCED[i] { PI - 0.03 } else { 0.03 };
                    let phi = if BALANCED[i] { PI } else { 0.0 };
                    states[i] = (lerp(PI * 0.5, dest_th, e), phi);
                }
                states[7] = (PI * 0.5, PI);
                "DEUTSCH–JOZSA · H⊗7 INTERFERENCE"
            } else {
                // Measurement: non-zero bitstring |1010110> => BALANCED in 1 query!
                for i in 0..7 {
                    states[i] = (if BALANCED[i] { PI - 0.03 } else { 0.03 }, 0.0);
                }
                states[7] = (PI * 0.5, PI + (u - 9.0) * 0.5);
                "DEUTSCH–JOZSA · BALANCED |1010110⟩ (1 QUERY)"
            };

            (states, ent, label)
        }

        // Shor's Algorithm (N = 15, a = 7, period r = 4):
        // Counting register q0..q3 (4 qubits), Work register q4..q7 (4 qubits)
        QuantumCircuit::Shor => {
            let cycle = 14.5;
            let u = elapsed.rem_euclid(cycle);

            let label = if u < 1.6 {
                // Init |0000>|0001> (q7 = |1>)
                let e = ease_in_out(u / 1.2);
                for i in 0..7 {
                    states[i] = (0.03, 0.0);
                }
                states[7] = (lerp(0.03, PI - 0.03, e), 0.0);
                "SHOR (N=15, a=7) · INIT |0000⟩|0001⟩"
            } else if u < 3.4 {
                // H^{\otimes 4} on counting register q0..q3
                let e = ease_in_out((u - 1.6) / 1.4);
                for i in 0..4 {
                    states[i] = (lerp(0.03, PI * 0.5, e), 0.0);
                }
                for i in 4..7 {
                    states[i] = (0.03, 0.0);
                }
                states[7] = (PI - 0.03, 0.0);
                "SHOR · H⊗4 COUNTING SUPERPOSITION"
            } else if u < 7.6 {
                // Modular Exponentiation U_{7^x mod 15}: controlled-U^{2^k} entangles counting & work
                let p = (u - 3.4) / 4.2;
                let active_ctrl = (p * 4.0).floor().min(3.0) as usize;
                let sub = (p * 4.0).fract();
                let glow = (sub * PI).sin();

                // Counting qubits accumulate phase multiples of 2*PI/r = PI/2
                for k in 0..4 {
                    let done = if k < active_ctrl {
                        1.0
                    } else if k == active_ctrl {
                        ease_in_out(sub)
                    } else {
                        0.0
                    };
                    // Period r = 4 -> target phase kickback for s=1: phi_k = 2*PI * (2^k / 4)
                    let target_phi = TAU * ((1_u32 << k) as f64) / 4.0;
                    states[k] = (PI * 0.5, target_phi * done + pulse);
                }

                // Work register q4..q7 cycles through 7^x mod 15 in {1, 7, 4, 13}
                for w in 4..8 {
                    let freq = 2.4 + (w - 4) as f64 * 0.7;
                    let th = PI * 0.5 + 1.1 * (u * freq + w as f64).sin();
                    let ph = u * (1.8 + (w - 4) as f64 * 0.5);
                    states[w] = (th, ph);
                    ent[active_ctrl][w] = glow;
                }

                "SHOR · MODULAR EXP U(7ˣ mod 15)"
            } else if u < 11.4 {
                // Inverse QFT on counting register q0..q3 -> rotates harmonic phases into |0100> (s=4 => s/16 = 1/4)
                let p = (u - 7.6) / 3.8;
                let e = ease_in_out(p);
                let glow = (p * PI).sin();

                // Final counting measurement peak |0100> (q1 = |1>, q0,q2,q3 = |0>)
                const COUNT_OUT: [bool; 4] = [false, true, false, false];
                for k in 0..4 {
                    let start_phi = TAU * ((1_u32 << k) as f64) / 4.0;
                    let dest_th = if COUNT_OUT[k] { PI - 0.03 } else { 0.03 };
                    let rot_phase = start_phi * (1.0 - e) + (if COUNT_OUT[k] { PI * e } else { 0.0 });
                    states[k] = (lerp(PI * 0.5, dest_th, ease_in_out((p - 0.25).max(0.0) / 0.75)), rot_phase);
                }
                // Controlled-phase gates across counting register
                for i in 0..4 {
                    for j in (i + 1)..4 {
                        ent[i][j] = glow;
                    }
                }
                // Work register settles into collapsed eigenstate |0111> (7 mod 15)
                const WORK_COLLAPSE: [bool; 4] = [false, true, true, true];
                for w in 0..4 {
                    let dest_th = if WORK_COLLAPSE[w] { PI - 0.04 } else { 0.04 };
                    states[4 + w] = (lerp(PI * 0.5, dest_th, e), (1.0 - e) * 2.0);
                }
                "SHOR · INVERSE QFT† ON COUNTING REG"
            } else {
                // Measurement & continued fractions: |0100> -> s/16 = 1/4 -> r = 4 -> gcd(7²±1, 15) = {3, 5}
                const FINAL_BITS: [bool; 8] = [false, true, false, false, false, true, true, true];
                for i in 0..8 {
                    states[i] = (if FINAL_BITS[i] { PI - 0.03 } else { 0.03 }, 0.0);
                }
                "SHOR · PERIOD r=4 → 15 = 3 × 5"
            };

            (states, ent, label)
        }
    }
}

/// Pure-Rust Interactive 3D Bloch Sphere Qubit Array Centerpiece with live sample
/// quantum circuits (Grover's, Deutsch-Jozsa, Shor's) and click-and-drag 3D rotation.
#[component]
pub fn QuantumOrrery(dark: bool) -> Element {
    let state = use_hook(|| Rc::new(RefCell::new(BlochArrayState::default())));
    state.borrow_mut().dark = dark;

    let mut active_circuit = use_signal(|| QuantumCircuit::Free);
    let stage_caption = use_signal(String::new);

    let canvas_ref = use_hook(|| Rc::new(RefCell::new(Option::<web_sys::HtmlCanvasElement>::None)));
    let alive = use_hook(|| Rc::new(RefCell::new(true)));

    let alive_drop = alive.clone();
    use_drop(move || {
        *alive_drop.borrow_mut() = false;
    });

    let st_mount = state.clone();
    let cv_mount = canvas_ref.clone();
    let al_mount = alive.clone();

    let on_mounted = move |_ev: MountedEvent| {
        let Some(win) = web_sys::window() else { return };
        let Some(doc) = win.document() else { return };
        let Some(el) = doc.get_element_by_id("cadillion-orrery-canvas") else { return };
        let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() else { return };
        *cv_mount.borrow_mut() = Some(canvas.clone());

        let ctx_opt = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok());
        let Some(ctx) = ctx_opt else { return };

        let st_loop = st_mount.clone();
        let cv_loop = cv_mount.clone();
        let al_loop = al_mount.clone();
        let mut cap_sig = stage_caption;
        let last_label = Rc::new(RefCell::new(String::new()));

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
                    .clamp(1.0, 2.0);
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

                let snap = {
                    let mut st = st_loop.borrow_mut();
                    if st.reset_clock {
                        st.circuit_start_s = t;
                        st.reset_clock = false;
                    }
                    st.pulse = (st.pulse - 0.016).max(0.0);
                    if !st.dragging {
                        st.rot_x += st.vel_x;
                        st.rot_y += st.vel_y;
                        st.vel_x *= 0.92;
                        st.vel_y *= 0.92;
                        if st.vel_x.abs() < 0.0002 && st.vel_y.abs() < 0.0002 {
                            st.rot_y += 0.0018;
                        }
                    }
                    *st
                };

                let label = draw_bloch_array(&ctx, w, h, t, snap);
                if *last_label.borrow() != label {
                    *last_label.borrow_mut() = label.to_string();
                    cap_sig.set(label.to_string());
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

    let st_down = state.clone();
    let st_move = state.clone();
    let st_up = state.clone();
    let st_cancel = state.clone();
    let st_leave = state.clone();
    let st_click = state.clone();

    let st_btn_g = state.clone();
    let st_btn_dj = state.clone();
    let st_btn_s = state.clone();

    let cur_circ = *active_circuit.read();
    let cur_cap = stage_caption.read().clone();

    rsx! {
        div {
            class: "orrery-wrap",
            onpointerdown: move |e| e.stop_propagation(),
            onclick: move |e| e.stop_propagation(),

            div {
                class: "study-stage",
                title: "Drag to rotate 3D Bloch sphere array · Click to phase-kick",
                onpointerdown: move |e| {
                    e.stop_propagation();
                    let coords = e.client_coordinates();
                    let mut st = st_down.borrow_mut();
                    st.dragging = true;
                    st.drag_moved = false;
                    st.last_x = coords.x;
                    st.last_y = coords.y;
                    st.vel_x = 0.0;
                    st.vel_y = 0.0;
                },
                onpointermove: move |e| {
                    let mut st = st_move.borrow_mut();
                    if st.dragging {
                        e.stop_propagation();
                        let coords = e.client_coordinates();
                        let dx = coords.x - st.last_x;
                        let dy = coords.y - st.last_y;
                        if dx.hypot(dy) > 2.5 {
                            st.drag_moved = true;
                        }
                        st.rot_y += dx * 0.0095;
                        st.rot_x += dy * 0.0095;
                        st.vel_y = dx * 0.0065;
                        st.vel_x = dy * 0.0065;
                        st.last_x = coords.x;
                        st.last_y = coords.y;
                    }
                },
                onpointerup: move |e| {
                    e.stop_propagation();
                    st_up.borrow_mut().dragging = false;
                },
                onpointercancel: move |e| {
                    e.stop_propagation();
                    st_cancel.borrow_mut().dragging = false;
                },
                onpointerleave: move |_| {
                    st_leave.borrow_mut().dragging = false;
                },
                onclick: move |e| {
                    e.stop_propagation();
                    let mut st = st_click.borrow_mut();
                    if !st.drag_moved {
                        st.pulse = 1.0;
                    }
                    st.drag_moved = false;
                },
                canvas {
                    id: "cadillion-orrery-canvas",
                    class: "study-canvas",
                    onmounted: on_mounted,
                }
            }

            // Sample Quantum Circuit Controls
            div { class: "circuit-bar",
                button {
                    r#type: "button",
                    class: if cur_circ == QuantumCircuit::Grover { "circuit-btn is-active" } else { "circuit-btn" },
                    onclick: move |e| {
                        e.stop_propagation();
                        let next = if *active_circuit.read() == QuantumCircuit::Grover {
                            QuantumCircuit::Free
                        } else {
                            QuantumCircuit::Grover
                        };
                        active_circuit.set(next);
                        let mut st = st_btn_g.borrow_mut();
                        st.circuit = next;
                        st.reset_clock = true;
                    },
                    "Grover"
                }
                button {
                    r#type: "button",
                    class: if cur_circ == QuantumCircuit::DeutschJozsa { "circuit-btn is-active" } else { "circuit-btn" },
                    onclick: move |e| {
                        e.stop_propagation();
                        let next = if *active_circuit.read() == QuantumCircuit::DeutschJozsa {
                            QuantumCircuit::Free
                        } else {
                            QuantumCircuit::DeutschJozsa
                        };
                        active_circuit.set(next);
                        let mut st = st_btn_dj.borrow_mut();
                        st.circuit = next;
                        st.reset_clock = true;
                    },
                    "Deutsch–Jozsa"
                }
                button {
                    r#type: "button",
                    class: if cur_circ == QuantumCircuit::Shor { "circuit-btn is-active" } else { "circuit-btn" },
                    onclick: move |e| {
                        e.stop_propagation();
                        let next = if *active_circuit.read() == QuantumCircuit::Shor {
                            QuantumCircuit::Free
                        } else {
                            QuantumCircuit::Shor
                        };
                        active_circuit.set(next);
                        let mut st = st_btn_s.borrow_mut();
                        st.circuit = next;
                        st.reset_clock = true;
                    },
                    "Shor"
                }
            }

            if !cur_cap.is_empty() {
                div { class: "circuit-readout", "{cur_cap}" }
            }
        }
    }
}

fn draw_bloch_ring(
    ctx: &web_sys::CanvasRenderingContext2d,
    center_world: Vec3,
    center_view: Vec3,
    radius: f64,
    plane: u8,
    rx: f64,
    ry: f64,
    cx: f64,
    cy: f64,
    fov: f64,
    front_stroke: &str,
    back_stroke: &str,
) {
    const SEG: usize = 36;
    let mut pts = [(0.0_f64, 0.0_f64, false); SEG + 1];
    for s in 0..=SEG {
        let a = (s as f64 / SEG as f64) * TAU;
        let (sa, ca) = a.sin_cos();
        let local = match plane {
            0 => Vec3::new(ca * radius, sa * radius, 0.0),
            1 => Vec3::new(ca * radius, 0.0, sa * radius),
            _ => Vec3::new(0.0, ca * radius, sa * radius),
        };
        let v = rotate_view(center_world.add(local), rx, ry);
        let (sx, sy, _) = project(v, cx, cy, fov);
        pts[s] = (sx, sy, v.z >= center_view.z);
    }

    ctx.set_stroke_style_str(back_stroke);
    ctx.set_line_width(0.75);
    ctx.begin_path();
    for s in 0..SEG {
        if !pts[s].2 || !pts[s + 1].2 {
            ctx.move_to(pts[s].0, pts[s].1);
            ctx.line_to(pts[s + 1].0, pts[s + 1].1);
        }
    }
    ctx.stroke();

    ctx.set_stroke_style_str(front_stroke);
    ctx.set_line_width(1.0);
    ctx.begin_path();
    for s in 0..SEG {
        if pts[s].2 && pts[s + 1].2 {
            ctx.move_to(pts[s].0, pts[s].1);
            ctx.line_to(pts[s + 1].0, pts[s + 1].1);
        }
    }
    ctx.stroke();
}

/// 8 Mutually Tangent 3D Bloch Spheres in a 2D Planar Ring + 28 Entanglement Chords
fn draw_bloch_array(
    ctx: &web_sys::CanvasRenderingContext2d,
    w: f64,
    h: f64,
    t: f64,
    st: BlochArrayState,
) -> &'static str {
    ctx.clear_rect(0.0, 0.0, w, h);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let r = w.min(h) * 0.43;
    let fov = r * 4.4;

    // Soft Alphonse Mucha circular watercolor wash halo
    let washes: [(f64, f64, f64, &str, &str); 3] = if st.dark {
        [
            (-0.18, -0.14, 0.74, "rgba(74, 178, 168, 0.16)", "rgba(74, 178, 168, 0.0)"),
            (0.20, -0.05, 0.70, "rgba(214, 168, 94, 0.14)", "rgba(214, 168, 94, 0.0)"),
            (0.00, 0.20, 0.66, "rgba(202, 114, 88, 0.12)", "rgba(202, 114, 88, 0.0)"),
        ]
    } else {
        [
            (-0.18, -0.14, 0.80, "rgba(128, 186, 172, 0.26)", "rgba(128, 186, 172, 0.0)"),
            (0.20, -0.05, 0.76, "rgba(230, 192, 128, 0.28)", "rgba(230, 192, 128, 0.0)"),
            (0.00, 0.20, 0.72, "rgba(218, 152, 130, 0.20)", "rgba(218, 152, 130, 0.0)"),
        ]
    };

    for (ox, oy, rad_f, c0, c1) in washes {
        let bx = cx + ox * r + (t * 0.24 + ox * 5.0).sin() * 3.5;
        let by = cy + oy * r + (t * 0.20 + oy * 5.0).cos() * 3.5;
        if let Ok(g) = ctx.create_radial_gradient(bx, by, 2.0, bx, by, r * rad_f) {
            let _ = g.add_color_stop(0.0, c0);
            let _ = g.add_color_stop(1.0, c1);
            ctx.set_fill_style_canvas_gradient(&g);
            ctx.begin_path();
            let _ = ctx.arc(bx, by, r * rad_f, 0.0, TAU);
            ctx.fill();
        }
    }

    const N: usize = 8;
    let ring_r = r * 0.64;
    let sphere_r = ring_r * (PI / N as f64).sin();

    // Rich per-qubit orbital variance in Free mode
    const QUBIT_PARAMS: [(f64, f64, f64, f64, f64, f64); N] = [
        (0.86, 0.52, 0.92, 0.35, 0.20, 0.00),
        (1.24, 0.73, 1.18, -0.62, 0.85, 0.91),
        (0.71, 0.91, 0.68, 0.88, -0.45, 1.74),
        (1.38, 0.44, 1.26, -0.30, 1.30, 2.58),
        (0.95, 0.82, 0.84, 0.74, 0.62, 3.37),
        (1.17, 0.59, 1.10, -0.82, -0.95, 4.19),
        (0.78, 1.05, 0.76, 0.48, -1.20, 5.02),
        (1.31, 0.66, 1.02, -0.54, 0.40, 5.79),
    ];

    let (circ_states, ent_mat, stage_label) = if st.circuit != QuantumCircuit::Free {
        eval_circuit(st.circuit, (t - st.circuit_start_s).max(0.0), st.pulse)
    } else {
        ([(0.0, 0.0); N], [[0.0; N]; N], "")
    };

    let mut centers_world = [Vec3::new(0.0, 0.0, 0.0); N];
    let mut centers_view = [Vec3::new(0.0, 0.0, 0.0); N];
    let mut nodes_view = [Vec3::new(0.0, 0.0, 0.0); N];
    let mut nodes_proj = [(0.0_f64, 0.0_f64, 1.0_f64); N];

    // Subtle planar ring connecting the 8 Bloch sphere centers in the 2D array
    ctx.set_stroke_style_str(if st.dark {
        "rgba(236, 231, 220, 0.14)"
    } else {
        "rgba(26, 33, 31, 0.11)"
    });
    ctx.set_line_width(0.9);
    ctx.begin_path();
    for s in 0..=48 {
        let a = (s as f64 / 48.0) * TAU;
        let v = rotate_view(Vec3::new(a.cos() * ring_r, a.sin() * ring_r, 0.0), st.rot_x, st.rot_y);
        let (sx, sy, _) = project(v, cx, cy, fov);
        if s == 0 {
            ctx.move_to(sx, sy);
        } else {
            ctx.line_to(sx, sy);
        }
    }
    ctx.stroke();

    // Compute 3D Bloch sphere centers and qubit state vectors
    for i in 0..N {
        let a = (i as f64 / N as f64) * TAU;
        let cw = Vec3::new(a.cos() * ring_r, a.sin() * ring_r, 0.0);
        centers_world[i] = cw;
        centers_view[i] = rotate_view(cw, st.rot_x, st.rot_y);

        let bloch_local = if st.circuit == QuantumCircuit::Free {
            let (w_phi, w_theta, amp_theta, tilt_x, tilt_z, phi0) = QUBIT_PARAMS[i];
            let kick = st.pulse * 2.4 * (1.0 + 0.15 * (i as f64));
            let phi = t * w_phi + phi0 + kick;
            let theta = PI * 0.5 + amp_theta * (t * w_theta + phi0 * 1.3 + st.pulse * 1.2).sin();
            Vec3::new(
                theta.sin() * phi.cos() * sphere_r,
                theta.sin() * phi.sin() * sphere_r,
                theta.cos() * sphere_r,
            )
            .rot_x(tilt_x)
            .rot_z(tilt_z)
        } else {
            let (theta, phi) = circ_states[i];
            Vec3::new(
                theta.sin() * phi.cos() * sphere_r,
                theta.sin() * phi.sin() * sphere_r,
                theta.cos() * sphere_r,
            )
        };

        let nw = cw.add(bloch_local);
        let nv = rotate_view(nw, st.rot_x, st.rot_y);
        nodes_view[i] = nv;
        nodes_proj[i] = project(nv, cx, cy, fov);
    }

    // Depth-sort the 8 Bloch spheres back-to-front by view-space z
    let mut order: [usize; N] = [0, 1, 2, 3, 4, 5, 6, 7];
    order.sort_by(|&a, &b| {
        centers_view[a]
            .z
            .partial_cmp(&centers_view[b].z)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let (
        sphere_fill,
        sphere_outline,
        eq_front,
        eq_back,
        mer_front,
        mer_back,
        axis_stroke,
        vec_stroke,
        node_fill,
        node_glow,
    ) = if st.dark {
        (
            "rgba(238, 233, 222, 0.045)",
            "rgba(236, 231, 220, 0.42)",
            "rgba(104, 214, 202, 0.42)",
            "rgba(104, 214, 202, 0.14)",
            "rgba(216, 169, 98, 0.30)",
            "rgba(216, 169, 98, 0.10)",
            "rgba(236, 231, 220, 0.22)",
            "rgba(216, 169, 98, 0.88)",
            "#faf7f0",
            "rgba(104, 214, 202, 0.45)",
        )
    } else {
        (
            "rgba(255, 253, 248, 0.30)",
            "rgba(26, 33, 31, 0.34)",
            "rgba(35, 117, 109, 0.42)",
            "rgba(35, 117, 109, 0.14)",
            "rgba(176, 119, 53, 0.32)",
            "rgba(176, 119, 53, 0.11)",
            "rgba(26, 33, 31, 0.18)",
            "rgba(184, 86, 58, 0.82)",
            "#1a211f",
            "rgba(35, 117, 109, 0.38)",
        )
    };

    for &i in &order {
        let cw = centers_world[i];
        let cv = centers_view[i];
        let (scx, scy, scale) = project(cv, cx, cy, fov);
        let proj_r = sphere_r * scale;

        ctx.set_fill_style_str(sphere_fill);
        ctx.set_stroke_style_str(sphere_outline);
        ctx.set_line_width(1.1);
        ctx.begin_path();
        let _ = ctx.arc(scx, scy, proj_r, 0.0, TAU);
        ctx.fill();
        ctx.stroke();

        // |0> (North, +Z) to |1> (South, -Z) polar axis
        let p_north = rotate_view(cw.add(Vec3::new(0.0, 0.0, sphere_r)), st.rot_x, st.rot_y);
        let p_south = rotate_view(cw.add(Vec3::new(0.0, 0.0, -sphere_r)), st.rot_x, st.rot_y);
        let (nx, ny, _) = project(p_north, cx, cy, fov);
        let (sx, sy, _) = project(p_south, cx, cy, fov);
        ctx.set_stroke_style_str(axis_stroke);
        ctx.set_line_width(0.8);
        ctx.begin_path();
        ctx.move_to(nx, ny);
        ctx.line_to(sx, sy);
        ctx.stroke();

        draw_bloch_ring(ctx, cw, cv, sphere_r, 0, st.rot_x, st.rot_y, cx, cy, fov, eq_front, eq_back);
        draw_bloch_ring(ctx, cw, cv, sphere_r, 1, st.rot_x, st.rot_y, cx, cy, fov, mer_front, mer_back);

        // Bloch state vector ray from center -> surface state
        let (qx, qy, _) = nodes_proj[i];
        ctx.set_stroke_style_str(vec_stroke);
        ctx.set_line_width(1.35);
        ctx.begin_path();
        ctx.move_to(scx, scy);
        ctx.line_to(qx, qy);
        ctx.stroke();
    }

    // Draw all 28 pairwise 3D entanglement chords (highlighted dynamically by active circuit gates)
    for i in 0..N {
        for j in (i + 1)..N {
            let is_perimeter = j == i + 1 || (i == 0 && j == N - 1);
            let gate_glow = ent_mat[i][j];
            let avg_z = (nodes_view[i].z + nodes_view[j].z) * 0.5;
            let depth_t = ((avg_z / r.max(1.0)) * 0.5 + 0.5).clamp(0.15, 1.0);

            let (stroke, lw) = if gate_glow > 0.06 {
                let a = (0.35 + 0.60 * gate_glow).clamp(0.0, 0.95);
                let col = if st.dark {
                    format!("rgba(218, 168, 92, {:.3})", a)
                } else {
                    format!("rgba(184, 86, 58, {:.3})", a)
                };
                (col, 1.2 + 1.4 * gate_glow)
            } else {
                let alpha = if is_perimeter {
                    0.35 + 0.45 * depth_t
                } else {
                    0.16 + 0.36 * depth_t
                };
                let col = if is_perimeter {
                    if st.dark {
                        format!("rgba(104, 214, 202, {:.3})", alpha)
                    } else {
                        format!("rgba(35, 117, 109, {:.3})", alpha)
                    }
                } else if st.dark {
                    format!("rgba(236, 231, 220, {:.3})", alpha)
                } else {
                    format!("rgba(26, 33, 31, {:.3})", alpha)
                };
                let w_line = if is_perimeter {
                    1.35 * (0.7 + 0.4 * depth_t)
                } else {
                    0.85 * (0.7 + 0.4 * depth_t)
                };
                (col, w_line)
            };

            ctx.set_stroke_style_str(&stroke);
            ctx.set_line_width(lw);
            ctx.begin_path();
            ctx.move_to(nodes_proj[i].0, nodes_proj[i].1);
            ctx.line_to(nodes_proj[j].0, nodes_proj[j].1);
            ctx.stroke();
        }
    }

    // Crisp depth-scaled qubit state dots on each Bloch sphere surface
    let mut node_order: [usize; N] = [0, 1, 2, 3, 4, 5, 6, 7];
    node_order.sort_by(|&a, &b| {
        nodes_view[a]
            .z
            .partial_cmp(&nodes_view[b].z)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for &i in &node_order {
        let (nx, ny, scale) = nodes_proj[i];
        let dot_r = (2.6 * scale).clamp(1.8, 3.8);
        ctx.set_fill_style_str(node_glow);
        ctx.begin_path();
        let _ = ctx.arc(nx, ny, dot_r * 2.1, 0.0, TAU);
        ctx.fill();

        ctx.set_fill_style_str(node_fill);
        ctx.begin_path();
        let _ = ctx.arc(nx, ny, dot_r, 0.0, TAU);
        ctx.fill();
    }

    stage_label
}
