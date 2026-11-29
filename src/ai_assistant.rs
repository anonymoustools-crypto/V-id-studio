//! VØID AI Assistant — Gemini chat and Luau/code drafting.
//! Generated code is text only; it is never executed or applied automatically.
use std::sync::{mpsc, Mutex, OnceLock};
use egui::{RichText, TextEdit};
use serde_json::{json, Value};

const MODEL: &str = "gemini-2.5-flash";
const KEY_USER: &str = "void-gemini-api-key";

struct State {
    open: bool,
    key_input: String,
    key_status: String,
    prompt: String,
    transcript: Vec<(bool, String)>,
    busy: bool,
    tx: mpsc::Sender<Result<String, String>>,
    rx: mpsc::Receiver<Result<String, String>>,
}
impl State {
    fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let key_status = match rustudio_account::PublishKeyStore::load() {
            Ok(Some(_)) => "Gemini API key saved in device keychain".to_string(),
            Ok(None) => "No Gemini API key saved".to_string(),
            Err(e) => format!("Secure storage unavailable: {e}"),
        };
        Self { open: false, key_input: String::new(), key_status, prompt: String::new(),
            transcript: Vec::new(), busy: false, tx, rx }
    }
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> { STATE.get_or_init(|| Mutex::new(State::new())) }

fn request(key: String, prompt: String, tx: mpsc::Sender<Result<String, String>>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{MODEL}:generateContent");
        let body = json!({
            "system_instruction": { "parts": [{ "text": "You are VØID AI Assistant inside a Roblox game editor. Help create games and write Roblox Luau. Explain assumptions briefly. Return code in fenced code blocks when useful. Never claim code was applied. Do not provide exploit, credential theft, or anti-cheat bypass code." }] },
            "contents": [{ "role": "user", "parts": [{ "text": prompt }] }],
            "generationConfig": { "temperature": 0.7, "maxOutputTokens": 4096 }
        });
        let result = (|| -> Result<String, String> {
            let response = ureq::post(&url).header("x-goog-api-key", &key).send_json(&body).map_err(|e| format!("Gemini request failed: {e}"))?;
            let value: Value = response.into_body().read_json().map_err(|e| format!("Gemini response could not be read: {e}"))?;
            if let Some(message) = value.get("error").and_then(|e| e.get("message")).and_then(Value::as_str) {
                return Err(message.to_string());
            }
            value.pointer("/candidates/0/content/parts/0/text").and_then(Value::as_str)
                .map(str::to_owned).ok_or_else(|| "Gemini returned no text. Check model access and API quota.".to_string())
        })();
        let _ = tx.send(result);
        ctx.request_repaint();
    });
}

/// Draw the assistant window. Call once per editor frame.
pub fn show(ctx: &egui::Context) {
    let Ok(mut s) = state().lock() else { return; };
    while let Ok(result) = s.rx.try_recv() {
        s.busy = false;
        match result {
            Ok(answer) => s.transcript.push((false, answer)),
            Err(error) => s.transcript.push((false, format!("Gemini error: {error}"))),
        }
    }
    egui::Area::new(egui::Id::new("void_ai_access"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 42.0))
        .show(ctx, |ui| {
            if ui.button(RichText::new("✦ VØID AI").strong()).clicked() { s.open = !s.open; }
        });
    if !s.open { return; }
    let mut open = true;
    egui::Window::new("VØID AI Assistant").open(&mut open).default_width(480.0).default_height(560.0)
        .resizable(true).show(ctx, |ui| {
            ui.heading("Gemini API");
            ui.label("Your key is stored using the app's OS keychain / Android Keystore.");
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut s.key_input).password(true).hint_text("Paste Gemini API key"));
                if ui.button("Save key").clicked() {
                    match rustudio_account::PublishKeyStore::save_named(KEY_USER, &s.key_input) {
                        Ok(()) => { s.key_input.clear(); s.key_status = "API key saved securely".into(); }
                        Err(e) => s.key_status = format!("Could not save key: {e}"),
                    }
                }
                if ui.button("Clear").clicked() {
                    match rustudio_account::PublishKeyStore::clear_named(KEY_USER) {
                        Ok(()) => s.key_status = "Saved API key cleared".into(),
                        Err(e) => s.key_status = format!("Could not clear key: {e}"),
                    }
                }
            });
            ui.label(RichText::new(&s.key_status).weak());
            ui.separator();
            egui::ScrollArea::vertical().max_height(340.0).stick_to_bottom(true).show(ui, |ui| {
                for (user, message) in &s.transcript {
                    ui.label(RichText::new(if *user { "You" } else { "VØID AI" }).strong());
                    ui.add(egui::Label::new(message).wrap());
                    ui.add_space(8.0);
                }
                if s.busy { ui.spinner(); ui.label("Gemini is thinking…"); }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.button("Luau Generator").clicked() {
                    s.prompt = "Write a complete Roblox Luau script for this feature. Include where the Script or LocalScript belongs, explain important parts, and avoid deprecated APIs: ".into();
                }
                if ui.button("Fix Script").clicked() {
                    s.prompt = "Review this Roblox Luau script, identify bugs, then return a corrected complete version and explain the fixes. Script and error: ".into();
                }
                if ui.button("Build Game Plan").clicked() {
                    s.prompt = "Help me design a Roblox game. Give me a practical step-by-step plan, required objects, scripts, and Explorer hierarchy: ".into();
                }
                if ui.button("Object Builder").clicked() {
                    s.prompt = "Generate Roblox Luau code that creates the requested game objects using safe, documented Instance APIs. Explain where to run it; do not execute it: ".into();
                }
            });
            ui.add(TextEdit::multiline(&mut s.prompt).desired_rows(3).hint_text("Describe your game or ask for a Luau script…"));
            let ready = !s.busy && !s.prompt.trim().is_empty();
            if ui.add_enabled(ready, egui::Button::new("Send to Gemini")).clicked() {
                let prompt = std::mem::take(&mut s.prompt);
                let key = if !s.key_input.trim().is_empty() {
                    s.key_input.trim().to_string()
                } else {
                    match rustudio_account::PublishKeyStore::load_named(KEY_USER) {
                        Ok(Some(k)) => k,
                        Ok(None) => { s.transcript.push((false, "Add your Gemini API key above first.".into())); String::new() },
                        Err(e) => { s.transcript.push((false, format!("Secure key storage error: {e}"))); String::new() },
                    }
                };
                if !key.is_empty() {
                    s.transcript.push((true, prompt.clone()));
                    s.busy = true;
                    request(key, prompt, s.tx.clone(), ctx.clone());
                }
            }
            ui.label(RichText::new("AI output is a draft only. Review code before adding it to your project.").weak().small());
        });
    s.open = open;
}
