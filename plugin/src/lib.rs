use log::{log, Level};
use rea_rs::{
    // keys::{FVirt, KeyBinding, VKeys},
    // IntEnum,
    ActionHook, ActionKind, PluginContext,
    Reaper,
};
use rea_rs_macros::reaper_extension_plugin;
use reaper_levitanus::{
    // ffmpeg::{gui::gui, render_video},
    envelope_snap::register_envelope_actions,
    ffmpeg_new::ffmpeg_gui,
    normalization::normalize_all_takes_on_selected_items,
    otio_export::{
        export_otio_project, export_youtube_timecodes, set_project_fps, OtioFpsPolicy,
    },
};

#[reaper_extension_plugin]
fn plugin_main(context: PluginContext) -> anyhow::Result<()> {
    env_logger::init();
    log!(Level::Info, "reaper_levitanus extension... ");
    Reaper::init_global(context);
    // Swell::load(plugin_context);
    let rpr = Reaper::get_mut();
    let res = rpr.register_action(
        "LEVITANUS_NORM_TAKES",
        "normalize_all_takes_on_selected_items",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            normalize_all_takes_on_selected_items(false.into())
                .map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register normalize takes", err.to_string()),
        Ok(_) => (),
    }
    let res = rpr.register_action(
        "LEVITANUS_NORM_TAKES_CM_GN",
        "normalize_all_takes_on_selected_items (common gain)",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            normalize_all_takes_on_selected_items(true.into())
                .map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register normalize takes", err.to_string()),
        Ok(_) => (),
    }
    match register_envelope_actions(rpr) {
        Err(err) => error_box("can not register envelope actions", err.to_string()),
        Ok(_) => (),
    }
    let res = rpr.register_action(
        "LEVITANUS_FFMPEG_GUI",
        "ffmpeg GUI",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            ffmpeg_gui().map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register ffmpeg gui", err.to_string()),
        Ok(_) => (),
    }

    let res = rpr.register_action(
        "LEVITANUS_OTIO_EXPORT",
        "export OTIO timelines",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            export_otio_project().map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register OTIO export", err.to_string()),
        Ok(_) => (),
    }

    let res = rpr.register_action(
        "LEVITANUS_OTIO_FPS_MEDIAN",
        "set OTIO FPS to median",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            set_project_fps(OtioFpsPolicy::MedianVideo)
                .map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register OTIO FPS median", err.to_string()),
        Ok(_) => (),
    }

    let res = rpr.register_action(
        "LEVITANUS_OTIO_FPS_PROJECT",
        "set OTIO FPS to Project FPS",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            set_project_fps(OtioFpsPolicy::Project)
                .map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register OTIO FPS project", err.to_string()),
        Ok(_) => (),
    }

    let res = rpr.register_action(
        "LEVITANUS_OTIO_FPS_FIRST_VIDEO",
        "set OTIO FPS to first video in timeline",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            set_project_fps(OtioFpsPolicy::FirstVideo)
                .map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register OTIO FPS first video", err.to_string()),
        Ok(_) => (),
    }

    let res = rpr.register_action(
        "LEVITANUS_OTIO_YOUTUBE_TIMECODES",
        "export YouTube timecodes from markers",
        ActionKind::NotToggleable,
        |_: &mut ActionHook| {
            export_youtube_timecodes().map_err(|error| anyhow::anyhow!(error.to_string()))
        },
        None,
    );
    match res {
        Err(err) => error_box("can not register OTIO timecodes export", err.to_string()),
        Ok(_) => (),
    }

    Ok(())
}

/// Show error box with OK button to user
fn error_box(title: impl Into<String>, msg: impl Into<String>) {
    Reaper::get()
        .show_message_box(
            title,
            format!("Error occurred:\n{}", msg.into()),
            rea_rs::MessageBoxType::Ok,
        )
        .expect("Error while displaying error");
}
