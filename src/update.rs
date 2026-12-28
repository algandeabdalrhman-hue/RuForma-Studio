//! Looks for a newer release on GitHub and hands its download to the phone's browser.
use crate::theme::*;
use egui::*;
use std::sync::Mutex;

const LATEST: &str = "https://api.github.com/repos/imnotnathan99-dev/RuForma-Studio/releases?per_page=50";

#[derive(Clone)]
enum State { Closed, Checking, Latest, New(String, String), Failed(String) }
static STATE: Mutex<State> = Mutex::new(State::Closed);

fn numbers(v: &str) -> Vec<u32> { v.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect() }

fn ask() -> Result<State, String> {
    let agent = ureq::AgentBuilder::new().user_agent("RuFormaStudio").timeout(std::time::Duration::from_secs(20)).build();
    let text = match agent.get(LATEST).call() {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(404, _)) => return Err("No public release found yet".into()),
        Err(_) => return Err("Couldn't reach GitHub. Check the internet connection".into()),
    };
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    parallel_release(&v)
}

fn parallel_release(v:&serde_json::Value)->Result<State,String>{
    let mut best=numbers(env!("CARGO_PKG_VERSION"));
    let mut result=State::Latest;
    for release in v.as_array().ok_or("Invalid release list")? {
        if release["draft"] == true { continue; }
        let Some(tag)=release["tag_name"].as_str() else {continue};
        let Some(ver)=tag.strip_prefix("parallel-v") else {continue};
        if ver.split('.').count()!=3 || ver.split('.').any(|n|n.is_empty() || !n.bytes().all(|b|b.is_ascii_digit()) || n.parse::<u32>().is_err()){continue;}
        let version=numbers(ver);
        if version<=best {continue;}
        let url=format!("https://github.com/imnotnathan99-dev/RuForma-Studio/releases/download/{tag}/RuForma-Studio-Parallel.apk");
        if release["assets"].as_array().is_some_and(|a|a.iter().any(|file|file["browser_download_url"].as_str()==Some(url.as_str()) && file["state"]=="uploaded")){
            result=State::New(tag.to_string(),url);
            best=version;
        }
    }
    Ok(result)
}

// Separate from the optional manual-check popup, so closing a popup never
// dismisses a mandatory update. Check before opening a project or starting MCP.
#[cfg(target_os="android")]
static GATE:Mutex<State>=Mutex::new(State::Closed);

#[cfg(target_os="android")]
fn required_check()->State{
    ask().unwrap_or_else(State::Failed)
}

#[cfg(target_os="android")]
pub(crate) fn locked()->bool{!matches!(*GATE.lock().unwrap(),State::Latest)}

#[cfg(target_os="android")]
pub(crate) fn gate(ctx:&Context,loading:bool)->bool{
    let mut lock=GATE.lock().unwrap();
    if matches!(*lock,State::Closed){
        *lock=State::Checking;
        let wake=ctx.clone();
        std::thread::spawn(move||{
            let state=std::panic::catch_unwind(required_check).unwrap_or_else(|_|State::Failed("Version check interrupted".into()));
            *GATE.lock().unwrap()=state;
            wake.request_repaint();
        });
    }
    let state=lock.clone();
    drop(lock);
    if matches!(state,State::Latest) || (loading && matches!(state,State::Checking)){return false;}
    CentralPanel::default().show(ctx,|_|{});
    egui::Modal::new(Id::new("required-update")).show(ctx,|ui|{
        ui.set_width((ctx.screen_rect().width()-54.).clamp(210.,365.));
        match &state {
            State::New(tag,url)=>{
                ui.heading("Update required");
                ui.label(format!("Install RuForma Studio {tag} to continue. Your saved projects stay on this device."));
                if primary(ui,"Download update").clicked(){crate::mobile::ask(format!("update:{url}"));}
            }
            State::Failed(_)=>{
                ui.heading("Check your connection");
                ui.label("RuForma needs to verify the latest version before opening.");
                if primary(ui,"Retry").clicked(){*GATE.lock().unwrap()=State::Closed;ctx.request_repaint();}
            }
            _=>{ui.spinner();ui.label("Checking for updates…");return;}
        }
        ui.hyperlink_to("Open releases in browser","https://github.com/imnotnathan99-dev/RuForma-Studio/releases");
    });
    true
}

#[test]
fn studio_update_versions(){
    let mut v=serde_json::json!([
        {"tag_name":"v999.0.2","assets":[{"state":"uploaded","browser_download_url":"https://github.com/imnotnathan99-dev/RuForma-Studio/releases/download/v999.0.2/RuForma-Studio.apk"}]},
        {"tag_name":"parallel-v999.0.1","assets":[]}
    ]);
    assert!(matches!(parallel_release(&v),Ok(State::Latest)));
    v[1]["assets"]=serde_json::json!([{"state":"uploaded","browser_download_url":"https://github.com/imnotnathan99-dev/RuForma-Studio/releases/download/parallel-v999.0.1/RuForma-Studio-Parallel.apk"}]);
    assert!(matches!(parallel_release(&v),Ok(State::New(_,u)) if u.ends_with("/RuForma-Studio-Parallel.apk")));
}

pub(crate) fn check(ctx: &Context) {
    *STATE.lock().unwrap() = State::Checking;
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let found = ask().unwrap_or_else(State::Failed);
        let mut s = STATE.lock().unwrap();
        // Closed while still looking: stay closed.
        #[cfg(target_os="android")]
        if matches!(found,State::New(..)){*GATE.lock().unwrap()=found.clone();}
        if !matches!(*s, State::Closed) { *s = found; }
        drop(s);
        ctx.request_repaint();
    });
}

pub(crate) fn window(ctx: &Context) {
    let state = STATE.lock().unwrap().clone();
    if matches!(state, State::Closed) { return; }
    let mut open = true;
    Window::new(RichText::new("Update").font(bold(16.0))).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).open(&mut open).show(ctx, |ui| {
        ui.set_width(300.0);
        ui.label(format!("You have version {}", env!("CARGO_PKG_VERSION")));
        match &state {
            State::Checking => { ui.label(RichText::new("Checking...").color(DIM)); }
            State::Latest => { ui.label(RichText::new("That is the latest one.").color(DIM)); }
            State::Failed(e) => { ui.label(RichText::new(e).color(DIM)); }
            State::New(tag, url) => {
                ui.label(format!("{tag} is ready."));
                if primary(ui, "Download update").clicked() {
                    #[cfg(target_os = "android")]
                    crate::mobile::ask(format!("update:{url}"));
                    #[cfg(not(target_os = "android"))]
                    ctx.open_url(OpenUrl { url: url.clone(), new_tab: true });
                }
                ui.label(RichText::new(if cfg!(target_os = "android") { "Save your work first. Confirm installation when Android asks." } else { "Open the release to install the update." }).color(DIM));
            }
            State::Closed => {}
        }
    });
    if !open { *STATE.lock().unwrap() = State::Closed; }
}
