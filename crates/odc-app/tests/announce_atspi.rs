//! The window's announcements reach a screen reader through GTK's AT-SPI backend (code review
//! CRV-11). The window leaves GTK's `announce` out only where GTK has its test context, so with
//! an accessibility bus, as a desktop session has one, each announcement still goes out as
//! AT-SPI's `Announcement` event. The harness gives the checks a private accessibility bus with
//! at-spi2-core's registry on it, and a listener there hears what GTK sends.

mod common;

use std::collections::HashMap;
use std::future::poll_fn;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use common::{base, close, run_for, run_until, run_with_accessibility};
use futures_core::Stream;
use gtk::prelude::*;
use odc_app::theme::Tokens;
use odc_app::ui::window::Window;
use odc_app::ui::{Reason, Refused, Request};
use zbus::message::Type;
use zbus::wire::OwnedVariant;
use zbus::{MatchRule, MessageStream, connection};

/// How long GTK may take to reach the accessibility bus once the window shows, and an event to
/// arrive.
const HEARD_WITHIN: Duration = Duration::from_secs(10);

fn main() -> ExitCode {
    run_with_accessibility(&[("the_window_announces_through_at_spi", heard)])
}

/// What GTK announces on the accessibility bus, as a screen reader hears it: AT-SPI's
/// `Announcement` event of `org.a11y.atspi.Event.Object`, whose fourth value is the text (GTK
/// 4.24, `gtkatspicontext.c`). Listening once this returns.
fn listen() -> mpsc::Receiver<String> {
    let address = std::env::var("AT_SPI_BUS_ADDRESS").expect("the accessibility bus");
    let (said, heard) = mpsc::channel();
    let (ready, listening) = mpsc::channel();
    thread::spawn(move || {
        zbus::block_on(async move {
            let conn = connection::Builder::address(address.as_str())
                .build()
                .await
                .expect("a connection to the accessibility bus");
            let rule = MatchRule::builder()
                .msg_type(Type::Signal)
                .interface("org.a11y.atspi.Event.Object")
                .member("Announcement")
                .build()
                .expect("a rule");
            let mut stream = MessageStream::for_match_rule(rule, &conn, None)
                .await
                .expect("the events matched");
            let _ = ready.send(());
            while let Some(Ok(message)) = poll_fn(|cx| Pin::new(&mut stream).poll_next(cx)).await {
                type Event = (
                    String,
                    i32,
                    i32,
                    OwnedVariant,
                    HashMap<String, OwnedVariant>,
                );
                let Ok((_, _, _, text, _)) = message.body().deserialize::<Event>() else {
                    continue;
                };
                let Ok(text) = String::try_from(text) else {
                    continue;
                };
                if said.send(text).is_err() {
                    return;
                }
            }
        });
    });
    listening
        .recv_timeout(Duration::from_secs(5))
        .expect("the listener ready");
    heard
}

/// Runs GTK's main loop, asking `say` again each 100 ms, until the listener hears `text`.
fn hear(heard: &mpsc::Receiver<String>, text: &str, say: impl Fn()) {
    let until = Instant::now() + HEARD_WITHIN;
    loop {
        say();
        run_for(Duration::from_millis(100));
        if heard.try_iter().any(|got| got == text) {
            return;
        }
        assert!(
            Instant::now() < until,
            "{text:?} not heard on the accessibility bus within {HEARD_WITHIN:?}"
        );
    }
}

/// A shown window with GTK's own announcer: a confirmed Refresh and a refusal are each heard on
/// the accessibility bus. GTK reaches the bus as the window shows, so each is said again until
/// it is heard.
fn heard(app: &gtk::Application) {
    let heard = listen();
    let window = Window::new(
        app,
        |_: Request| {},
        PathBuf::from("/nonexistent/pci.ids"),
        &Tokens::default_theme(true),
    );
    window.widget().present();
    run_until("the window maps", || window.widget().is_mapped());
    window.state(base());
    hear(&heard, "Refreshed", || window.refreshed());
    // As before logind answers: the service refused (D75).
    hear(
        &heard,
        "Not changed. The service refused it. The journal says why.",
        || window.refusal(Refused::Change, &Reason::NotAuthorized),
    );
    close(window);
}
