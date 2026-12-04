pub mod bom_panel;
pub mod calendar_panel;
pub mod git_panel;
pub mod sidebar;
pub mod topbar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolMode {
    OrbitSelect,
    AddBund,
    Measure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveDrawer {
    None,
    Bom,
    Calendar,
    Git,
}

pub fn format_usd(amount: f32) -> String {
    let rounded = amount.round() as i64;
    let neg = rounded < 0;
    let abs = rounded.abs().to_string();
    let mut out = String::new();
    for (i, ch) in abs.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-${}", formatted)
    } else {
        format!("${}", formatted)
    }
}

/// Trigger a client-side file download in the browser (CSV, TOML, JSON).
pub fn trigger_download(filename: &str, content: &str, mime: &str) {
    use wasm_bindgen::JsCast;
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };

    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = doc.create_element("a") {
        if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
            a.set_href(&url);
            a.set_download(filename);
            a.click();
        }
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}
