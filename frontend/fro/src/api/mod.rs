//! Fetch helpers for every backend endpoint. Components never call reqwest
//! themselves: one module knows the paths and the response shapes.
use serde::Deserialize;

/// Absolute URL for a backend path, against the page's own origin.
///
/// reqwest on wasm rejects a relative URL ("builder error"). The backend
/// serves this bundle, and under `dx serve` Dioxus.toml proxies /api, so
/// the page origin is the right base in both cases.
pub fn api_url(path: &str) -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}{path}")
}

/// GET /api/health. Every field is `Option`, so a drifting backend degrades
/// to a blank cell rather than a failed parse. Mirrors the backend's json!
/// in backend/src/api/mod.rs - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Health {
    pub status: Option<String>,
    pub version: Option<String>,
    /// True when the backend answering is the one systemd started.
    pub systemd: Option<bool>,
}

pub async fn health() -> Result<Health, String> {
    get_json("/api/health").await
}

/// GET a backend path and parse its JSON body, whatever the status - the
/// backend's errors are JSON too.
///
/// A body that is not JSON never came from the backend: under `dx serve` it
/// is the proxy's answer when nothing listens on :3400, and on the deployed
/// page it is index.html from the SPA fallback (an unknown /api path). The
/// content type is checked first so the error says which.
pub async fn get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let res = reqwest::get(api_url(path))
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    let ctype = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !ctype.starts_with("application/json") {
        if ctype.starts_with("text/html") && status.is_success() {
            return Err(format!(
                "{path} is not a backend route (got the web page instead)"
            ));
        }
        // dx's proxy retries for 30 s, then answers 500 with a plain-text
        // reason and no content type. That reason is worth showing as is.
        let body = res.text().await.unwrap_or_default();
        let body: String = body.trim().chars().take(200).collect();
        return Err(format!(
            "backend not running - {path} answered {status}{}{body} (is `just run` up on :3400?)",
            if body.is_empty() { "" } else { ": " }
        ));
    }
    res.json::<T>()
        .await
        .map_err(|e| format!("{path}: unexpected JSON from the backend: {e}"))
}

/// GET /api/run/{arch}/tools. Mirrors backend/src/run.rs `Tools` - change
/// the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RunTools {
    /// The OS the backend runs on, whose programs it runs: "linux" or
    /// "windows".
    pub os: Option<String>,
    #[serde(default)]
    pub tools: Vec<RunTool>,
    pub sandbox: Option<String>,
    pub sandbox_required: Option<bool>,
    /// What guards a run: "bubblewrap", "job object" or "none".
    pub isolation: Option<String>,
    /// Why exercises cannot run here; None when they can.
    pub missing: Option<String>,
    /// Why a program that builds cannot be run here (an Arm Windows program
    /// on an x86-64 PC); None when it can.
    pub not_run: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RunTool {
    pub role: Option<String>,
    pub name: Option<String>,
    pub path: Option<String>,
}

pub async fn run_tools(arch: &str) -> Result<RunTools, String> {
    get_json(&format!("/api/run/{arch}/tools")).await
}

/// POST /api/run/{arch}. Mirrors run.rs `Outcome` and `Step`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct RunOutcome {
    /// The OS the program was built for: "linux" or "windows".
    pub os: Option<String>,
    /// "assemble", "link" or "run": the last step attempted.
    pub stage: Option<String>,
    pub assemble: Option<RunStep>,
    pub link: Option<RunStep>,
    pub run: Option<RunStep>,
    /// Set when the program built but cannot be run here: why.
    pub not_run: Option<String>,
    /// Set instead of the above when the app could not run it at all.
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct RunStep {
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    #[serde(default)]
    pub timed_out: bool,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub stderr: String,
    #[serde(default)]
    pub truncated: bool,
}

/// Err only when the backend could not be reached or answered something
/// that is not JSON; a refusal (no tools, not from this machine) comes back
/// as Ok with `error` set.
pub async fn run(arch: &str, source: &str) -> Result<RunOutcome, String> {
    let path = format!("/api/run/{arch}");
    let res = reqwest::Client::new()
        .post(api_url(&path))
        .json(&serde_json::json!({ "source": source }))
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let json = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| c.starts_with("application/json"));
    if !json {
        let status = res.status();
        return Err(format!(
            "backend not running - {path} answered {status} (is `just run` up on :3400?)"
        ));
    }
    res.json::<RunOutcome>()
        .await
        .map_err(|e| format!("{path}: unexpected JSON from the backend: {e}"))
}
