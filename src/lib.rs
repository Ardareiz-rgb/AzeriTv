slint::include_modules!();

#[derive(Clone)]
struct ChannelInfo {
    name: &'static str,
    country: &'static str,
    category: &'static str,
    url: &'static str,
    note: &'static str,
}

const CHANNELS: &[ChannelInfo] = &[
    ChannelInfo {
        name: "AzTV",
        country: "AZƏRBAYCAN",
        category: "Ümumi",
        url: "https://aztv.az/az/",
        note: "Rəsmi canlı yayım portalı",
    },
    ChannelInfo {
        name: "İctimai TV",
        country: "AZƏRBAYCAN",
        category: "Ümumi",
        url: "https://itv.az/",
        note: "Rəsmi kanal saytı",
    },
    ChannelInfo {
        name: "CBC Sport",
        country: "AZƏRBAYCAN",
        category: "İdman",
        url: "https://cbcsport.az/",
        note: "Rəsmi kanal saytı",
    },
    ChannelInfo {
        name: "TRT 1",
        country: "TÜRKİYƏ",
        category: "Ümumi",
        url: "https://www.trt.net.tr/",
        note: "TRT rəsmi portalı · canlı yayım bölməsi",
    },
    ChannelInfo {
        name: "TRT Haber",
        country: "TÜRKİYƏ",
        category: "Xəbər",
        url: "https://www.trthaber.com/",
        note: "TRT Haber rəsmi saytı",
    },
    ChannelInfo {
        name: "TRT Spor",
        country: "TÜRKİYƏ",
        category: "İdman",
        url: "https://www.trtspor.com.tr/",
        note: "TRT Spor rəsmi saytı",
    },
];

fn make_window() -> MainWindow {
    let window = MainWindow::new().expect("Failed to create AzeriTV window");
    let rows: Vec<ChannelRow> = CHANNELS
        .iter()
        .map(|channel| ChannelRow {
            name: channel.name.into(),
            country: channel.country.into(),
            category: channel.category.into(),
            url: channel.url.into(),
            note: channel.note.into(),
        })
        .collect();
    window.set_channels(rows.as_slice().into());
    window
}

#[cfg(target_os = "android")]
fn open_url(app: &slint::android::AndroidApp, url: &str) -> Result<(), String> {
    use jni::objects::{JObject, JValue};
    let app = app.clone();
    let url = url.to_owned();
    let callback_app = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let result = (|| -> jni::errors::Result<()> {
            let vm = unsafe { jni::JavaVM::from_raw(callback_app.vm_as_ptr() as _) }?;
            let mut env = vm.attach_current_thread()?;
            let activity_raw = callback_app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe { JObject::from_raw(activity_raw) };
            let jurl = env.new_string(&url)?;
            let uri = env.call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&JObject::from(jurl))],
            )?.l()?;
            let action = env.new_string("android.intent.action.VIEW")?;
            let intent = env.new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[JValue::Object(&JObject::from(action)), JValue::Object(&uri)],
            )?;
            env.call_method(
                &activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )?;
            Ok(())
        })();
        if let Err(error) = result {
            log_android_error(&format!("Could not open channel URL: {error}"));
        }
    }));
    Ok(())
}

#[cfg(target_os = "android")]
fn log_android_error(message: &str) {
    // Keep failure handling non-fatal; Android may not have a browser installed.
    eprintln!("{message}");
}

#[cfg(not(target_os = "android"))]
fn open_url(_app: &(), url: &str) -> Result<(), String> {
    webbrowser::open(url).map(|_| ()).map_err(|e| e.to_string())
}

fn connect_open_handler(window: &MainWindow, opener: impl Fn(&str) + 'static) {
    window.on_open_channel(move |url| opener(url.as_str()));
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = slint::android::init(app.clone()) {
        eprintln!("Slint Android initialization failed: {error}");
        return;
    }
    let window = make_window();
    let app_for_callback = app.clone();
    connect_open_handler(&window, move |url| {
        let _ = open_url(&app_for_callback, url);
    });
    if let Err(error) = window.run() {
        eprintln!("AzeriTV UI stopped: {error}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() {
    let window = make_window();
    connect_open_handler(&window, move |url| {
        let _ = open_url(&(), url);
    });
    window.run().expect("AzeriTV UI stopped unexpectedly");
}
