use crate::news::Question;
use std::collections::HashMap;
use zbus::Variant;
use zbus::export::ordered_stream::OrderedStreamExt;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

pub fn ask(question: &Question) -> Option<bool> {
    zruntime::block_on(notify(question)).unwrap_or_else(|e| {
        eprintln!("pitterpat: could not ask \"{}\": {e}", question.text);
        None
    })
}

async fn notify(q: &Question) -> zbus::Result<Option<bool>> {
    let bus = zbus::Connection::session().await?;
    let service = Some(SERVICE);
    let can: Vec<String> =
        bus.call_method(service, PATH, service, "GetCapabilities", &()).await?.body().deserialize()?;
    let buttons = can.iter().any(|c| c == "actions");
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SERVICE)
        .path(PATH)
        .build()?;
    let mut answers = zbus::MessageStream::for_match_rule(rule, &bus, None).await?;
    let actions = if buttons { vec!["yes", q.yes, "no", q.no] } else { Vec::new() };
    let hints = HashMap::from([("desktop-entry", Variant::from("io.github.rephlexzero.pitterpat"))]);
    let text = if buttons { q.text.clone() } else { q.hint.clone() };
    let icon = "io.github.rephlexzero.pitterpat";
    let note = ("Pitterpat", 0u32, icon, "Pitterpat", text, actions, hints, if buttons { 0i32 } else { -1 });
    let id: u32 = bus.call_method(service, PATH, service, "Notify", &note).await?.body().deserialize()?;
    if !buttons {
        return Ok(None);
    }
    while let Some(message) = answers.next().await {
        let message = message?;
        let member = message.header().member().map(|m| m.to_string()).unwrap_or_default();
        match member.as_str() {
            "ActionInvoked" => {
                let (from, key): (u32, String) = message.body().deserialize()?;
                if from == id && key != "default" {
                    return Ok(Some(key == "yes"));
                }
            }
            "NotificationClosed" => {
                let (from, _): (u32, u32) = message.body().deserialize()?;
                if from == id {
                    return Ok(None);
                }
            }
            _ => {}
        }
    }
    Ok(None)
}
