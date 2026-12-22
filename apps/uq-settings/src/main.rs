//! uQ's Settings app: a Kirigami window with a category sidebar and one page at a time.
//!
//! Single instance (spec §2.1): the first process owns `org.uq.Settings1`; a later
//! `uq-settings --page P --setting S` forwards `ShowPage(P, S)` to it and exits 0.
//!
//! `uq-settings --screenshots <dir>` renders every page offscreen into `<dir>/<page>.png` and
//! exits, without touching the session bus. (Test aid: with `UQ_SETTINGS_SHOTS_BUS` and an explicit
//! `DBUS_SESSION_BUS_ADDRESS` it also follows uqd on that bus, to draw the pages with data.)

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

mod about_model;
mod app;
mod appearance_model;
mod background_model;
mod bluetooth_model;
mod changes_model;
mod compat_model;
mod datetime_model;
mod defaultapps_model;
mod desktop_entries;
mod displays_model;
mod history_model;
mod icon_packs;
mod input_model;
mod instance;
mod keybinds_model;
mod login_screen_model;
mod look_model;
mod model_core;
mod network_model;
mod pages;
mod plugin_host;
mod plugins;
mod power_model;
mod prefs_model;
mod printers_model;
mod problems_model;
mod profiles_model;
mod region_model;
mod registry;
mod restore_model;
mod rules_model;
mod search;
mod services_model;
mod session;
mod shell_model;
mod sound_model;
mod sounds_model;
mod startup_model;
mod system_lists;
mod themes_model;
mod users_model;
mod wallpaper_model;
mod welcome_model;
mod window;
mod xkb_lists;
mod xkb_preview;

use app::Event;
use session::StartError;

#[derive(Parser)]
#[command(version, about = "uQ Settings")]
struct Args {
    /// The page to show (e.g. appearance, wallpaper).
    #[arg(long, default_value = "")]
    page: String,
    /// A setting on that page to highlight.
    #[arg(long, default_value = "")]
    setting: String,
    /// Show Welcome, the first-run tour (the same as `--page welcome`).
    #[arg(long, conflicts_with_all = ["page", "setting"])]
    welcome: bool,
    /// Render every page into this directory, then quit.
    #[arg(long, hide = true)]
    screenshots: Option<PathBuf>,
    /// With --screenshots: the window size, as WIDTHxHEIGHT (default 1920x1080), to check the
    /// pages at small sizes.
    #[arg(long, hide = true, value_name = "WxH", requires = "screenshots", value_parser = parse_size)]
    shot_size: Option<String>,
    /// With --screenshots: every tab of every page, a screen at a time down each, saved as
    /// `<page>--<n>-<tab>[-<m>].png` (a visual audit of the whole app).
    #[arg(long, hide = true, requires = "screenshots")]
    shot_tabs: bool,
    /// Open every page twice and print how long each took (components/BenchWalker.qml), then
    /// quit.
    #[arg(long, hide = true, conflicts_with = "screenshots")]
    bench_pages: bool,
    /// With --bench-pages: also save each page, as shown on the second visit, to this directory.
    #[arg(long, hide = true, requires = "bench_pages", value_name = "DIR")]
    bench_shots: Option<PathBuf>,
    /// Open pages as Settings did before pages were warmed (8 kept, none made early, none held
    /// back while reading), to measure against.
    #[arg(long, hide = true)]
    no_prewarm: bool,
    /// Read plugin pages from this directory instead of /usr/share/uq/settings/pages.
    #[arg(long, hide = true, value_name = "DIR")]
    plugin_dir: Option<PathBuf>,
    /// Print every page and setting this machine's Settings can show, as JSON, then quit
    /// (look=see>do_'s Settings results). Starts no window, bus or Qt.
    #[arg(long, hide = true, conflicts_with_all = ["page", "setting", "welcome", "screenshots"])]
    search_index: bool,
}

fn parse_size(s: &str) -> Result<String, String> {
    let ok = s.split_once('x').is_some_and(|(w, h)| {
        w.parse::<u16>().is_ok_and(|w| w > 0) && h.parse::<u16>().is_ok_and(|h| h > 0)
    });
    ok.then(|| s.to_string())
        .ok_or_else(|| "expected WIDTHxHEIGHT, e.g. 540x900".into())
}

fn main() -> ExitCode {
    uq_core::diag::log::init("uq-settings", "warn");
    let mut args = Args::parse();
    if args.welcome {
        args.page = app::WELCOME_PAGE.into();
    }
    if let Some(dir) = args.plugin_dir.clone() {
        plugins::set_dir(dir);
    }
    if args.search_index {
        let entries = app::page_entries(
            &plugins::scan_configured(),
            pages::login_screen::greeter_installed(),
        );
        println!("{}", registry::search_index_json(&entries));
        return ExitCode::SUCCESS;
    }
    if args.screenshots.is_some() && std::env::var_os("QT_QPA_PLATFORM").is_none() {
        // SAFETY: single-threaded here, before Qt, tokio or any other thread starts.
        unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen") };
    }

    if args.bench_pages {
        app::post(Event::Bench {
            plain: args.no_prewarm,
            shots: args
                .bench_shots
                .as_ref()
                .map(|d| d.display().to_string())
                .unwrap_or_default(),
        });
    } else if args.no_prewarm {
        app::post(Event::PlainPages);
    }
    // Queued before the bus is up, so a forwarded ShowPage lands after it.
    app::post(Event::Show {
        page: args.page.clone(),
        setting: args.setting.clone(),
    });

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("uq-settings: can't start the D-Bus runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Plugin pages: their commands and D-Bus requests run on this runtime, and pages installed
    // or removed while the app is open come and go (Phase 4 spec §2.3).
    plugin_host::set_runtime(runtime.handle().clone());
    let _session = match &args.screenshots {
        Some(dir) => {
            app::post(Event::ScreenshotDir(dir.display().to_string()));
            if let Some(size) = &args.shot_size {
                app::post(Event::ScreenshotSize(size.clone()));
            }
            if args.shot_tabs {
                app::post(Event::ScreenshotTabs);
            }
            // Only against a private bus the caller points us at; never the real session.
            if std::env::var_os("UQ_SETTINGS_SHOTS_BUS").is_none() {
                None
            } else if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
                eprintln!(
                    "uq-settings: UQ_SETTINGS_SHOTS_BUS needs DBUS_SESSION_BUS_ADDRESS set to a private bus; not connecting"
                );
                None
            } else {
                runtime
                    .block_on(session::follow_only())
                    .map_err(|e| {
                        eprintln!("uq-settings: can't follow uqd for the screenshots: {e}")
                    })
                    .ok()
            }
        }
        // A measuring run beside the real window: its own process, never forwarded to it.
        None if args.bench_pages => runtime
            .block_on(session::follow_only())
            .map_err(|e| eprintln!("uq-settings: no session bus for the bench ({e})"))
            .ok(),
        None => match runtime.block_on(session::start(&args.page, &args.setting)) {
            Ok(Some(session)) => Some(session),
            Ok(None) => return ExitCode::SUCCESS, // the running instance shows the page
            Err(StartError::NoBus(e)) => {
                eprintln!("uq-settings: no session bus ({e}); running without single instance");
                None
            }
            Err(StartError::Claim(e)) => {
                eprintln!("uq-settings: couldn't claim or reach org.uq.Settings1: {e}");
                return ExitCode::FAILURE;
            }
        },
    };

    if args.screenshots.is_none() {
        plugins::watch(runtime.handle(), |pages| app::post(Event::Plugins(pages)));
    }

    cxx_qt::init_qml_module!("org.uq.settings");
    // The Controls style (the KDE desktop style, drawn by uQ's Qt style, else Fusion) is chosen in
    // cpp/window.cpp, where the QML import paths are known.
    match window::ffi::uqs_run(
        env!("CARGO_PKG_VERSION"),
        "qrc:/qt/qml/org/uq/settings/qml/Main.qml",
        &app::theme_look(),
    ) {
        0 => ExitCode::SUCCESS,
        -1 => {
            eprintln!("uq-settings: the window couldn't be created (is Kirigami installed?)");
            ExitCode::FAILURE
        }
        _ => ExitCode::FAILURE,
    }
}
