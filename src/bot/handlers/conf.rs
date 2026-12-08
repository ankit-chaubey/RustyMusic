use crate::bot::req::Req;
use crate::notify::lang::{Lang, fill};

pub async fn show(r: &Req<'_>) {
    let w = r.w();
    let chat = r.ctx.settings.get(r.chat);
    let flag = if chat.admin_only { w.on } else { w.off };
    r.say
        .text(fill(w.settings, &[flag, chat.lang.code()]))
        .await;
}

pub async fn admin_only(r: &Req<'_>) {
    let to = match r.arg.to_ascii_lowercase().as_str() {
        "on" | "yes" | "1" => true,
        "off" | "no" | "0" => false,
        _ => !r.ctx.settings.get(r.chat).admin_only,
    };
    r.ctx.settings.update(r.chat, |c| c.admin_only = to);
    r.say.text(r.w().saved).await;
    show(r).await;
}

pub async fn lang(r: &Req<'_>) {
    let Some(lang) = Lang::parse(r.arg) else {
        return r.say.text(r.w().bad_lang).await;
    };
    r.ctx.settings.update(r.chat, |c| c.lang = lang);
    r.say.text(lang.words().saved).await;
}
