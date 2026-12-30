//! Optional, one-off QRIS donations. No webhook credentials on the device.
use ::image as img_codec;
use egui::*;
use serde_json::Value;
use std::{
    io::Read,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
const CHECKOUT: &str = "https://api.kipay.biz.id/pay/qpg_pub_FEyxlND6S9qE_OUKuUDnWAzjoNwi0cfI";
const API: &str =
    "https://api.kipay.biz.id/api/pay/qpg_pub_FEyxlND6S9qE_OUKuUDnWAzjoNwi0cfI/transactions";
const NOTE: &str = "ruforma-studio-donate";
type Result<T> = std::result::Result<T, String>;

fn amount(s: &str) -> Option<u64> {
    let s = s.trim();
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok().filter(|a| (1_000..=10_000_000).contains(a))
}
fn rp(n: u64) -> String {
    let mut s = n.to_string();
    let mut pos = s.len();
    while pos > 3 {
        pos -= 3;
        s.insert(pos, '.');
    }
    format!("Rp{s}")
}
#[derive(Clone)]
struct Order {
    id: String,
    total: u64,
    requested: u64,
    note: String,
    test: bool,
}
fn order(v: &Value, requested: u64, note: &str) -> Result<Order> {
    let id = v["trx_id"].as_str().unwrap_or("");
    let total = v["amount"].as_u64().unwrap_or_default();
    if id.is_empty()
        || id.len() > 96
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || v["note"] != note
        || v["requested_amount"] != requested
        || total < requested
        || v["unique_code"].as_u64() != Some(total - requested)
    {
        return Err("Transaction details did not match. Do not pay.".into());
    }
    Ok(Order {
        id: id.into(),
        total,
        requested,
        note: note.into(),
        test: v["mode"] != "production" || id.starts_with("SBX-"),
    })
}
fn confirmed(order: &Order, status: &str) -> bool {
    !order.test && status == "paid"
}
enum Reply {
    Qr(Order, ColorImage),
    Status(String),
}
fn read(r: std::result::Result<ureq::Response, ureq::Error>, limit: u64) -> Result<Vec<u8>> {
    let r = r.map_err(|e| match e {
        ureq::Error::Status(c, _) => {
            format!("KiPay returned HTTP {c}. Check the amount or try again later.")
        }
        _ => "KiPay is unreachable. Check your connection.".to_string(),
    })?;
    if r.status() != 200 && r.status() != 201 {
        return Err("Unexpected KiPay response.".into());
    }
    let mut b = vec![];
    r.into_reader()
        .take(limit + 1)
        .read_to_end(&mut b)
        .map_err(|_| "Incomplete response.")?;
    if b.len() as u64 > limit {
        return Err("Response too large.".into());
    }
    Ok(b)
}
fn request(n: u64, prior: Option<Order>) -> Result<Reply> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(14))
        .redirects(0)
        .build();
    let note = prior
        .as_ref()
        .map(|o| o.note.clone())
        .unwrap_or_else(|| format!("{NOTE}-{}", &crate::link::new_key()[..16]));
    let response = if let Some(ref o) = prior {
        agent.get(&format!("{API}/{}", o.id)).call()
    } else {
        agent
            .post(API)
            .set("Content-Type", "application/json")
            .send_string(&serde_json::json!({"amount":n,"note":note}).to_string())
    };
    let v: Value =
        serde_json::from_slice(&read(response, 65536)?).map_err(|_| "Invalid KiPay response.")?;
    let o = order(&v, n, &note)?;
    if let Some(old) = prior {
        if old.id != o.id || old.test != o.test || old.total != o.total {
            return Err("Inconsistent payment status.".into());
        }
        return Ok(Reply::Status(
            v["status"].as_str().unwrap_or("unknown").to_owned(),
        ));
    }
    if v["status"] != "pending" {
        return Err("This code is no longer payable.".into());
    }
    let url = format!("{API}/{}/qr.png", o.id);
    let bytes = read(agent.get(&url).call(), 1_048_576)?;
    if bytes.len() < 24
        || &bytes[..8] != b"\x89PNG\r\n\x1a\n"
        || bytes[16..20] != bytes[20..24]
        || !(80..=2048).contains(&u32::from_be_bytes(bytes[16..20].try_into().unwrap()))
    {
        return Err("Could not verify the QR image.".into());
    }
    let im = img_codec::load_from_memory_with_format(&bytes, img_codec::ImageFormat::Png)
        .map_err(|_| "Unreadable QR image.")?
        .to_rgba8();
    Ok(Reply::Qr(
        o,
        ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], &im),
    ))
}
#[derive(Default)]
pub struct Panel {
    pub open: bool,
    input: String,
    current: Option<(Order, TextureHandle)>,
    notice: Option<(Instant, u64)>,
    started: Option<Instant>,
    rx: Option<Receiver<Result<Reply>>>,
    check: Option<Instant>,
    message: String,
    finished: bool,
}
impl Panel {
    fn submit(&mut self, ctx: &Context, n: u64, o: Option<Order>) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(request(n, o));
            wake.request_repaint();
        });
    }
    fn update(&mut self, ctx: &Context) {
        if let Some(rx) = &self.rx {
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(TryRecvError::Empty) => return,
                Err(_) => Err("Request interrupted.".into()),
            };
            self.rx = None;
            match result {
                Ok(Reply::Qr(o, img)) => {
                    self.started = Some(Instant::now());
                    self.current = Some((
                        o,
                        ctx.load_texture("RuForma QRIS", img, TextureOptions::NEAREST),
                    ));
                    self.message = "Waiting for payment".into();
                }
                Ok(Reply::Status(s)) if s == "pending" => {
                    self.message = "Waiting for payment".into()
                }
                Ok(Reply::Status(s)) if s == "paid" || s == "expired" || s == "cancelled" => {
                    if let Some((order, _)) = &self.current {
                        if confirmed(order, &s) {
                            self.notice = Some((Instant::now(), order.requested));
                        }
                    }
                    self.message = if s == "paid" {
                        if self.current.as_ref().is_some_and(|(o, _)| o.test) {
                            "Sandbox simulation complete."
                        } else {
                            "Payment confirmed. Thank you for supporting RuForma Studio!"
                        }
                    } else {
                        "QR expired or cancelled. You can request another code."
                    }
                    .into();
                    self.current = None;
                    self.finished = true;
                }
                Ok(_) => {
                    self.message = "Status unknown. Check your wallet before paying again.".into()
                }
                Err(e) => self.message = e,
            }
            self.check = Some(Instant::now() + Duration::from_secs(6));
        }
        if self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(1200))
            && self.current.take().is_some()
        {
            self.message =
                "Tracking ended. Check the transaction in your wallet before trying again.".into();
            self.finished = true;
        }
        if let Some((o, _)) = &self.current {
            if self.check.is_some_and(|t| Instant::now() >= t) {
                self.submit(ctx, o.requested, Some(o.clone()));
            }
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
    pub fn show(&mut self, ctx: &Context) {
        self.update(ctx);
        let screen = ctx.screen_rect();
        if let Some((start, value)) = self.notice {
            let t = start.elapsed().as_secs_f32();
            if t >= 5.5 {
                self.notice = None;
            } else {
                let width = (screen.width() - 22.).clamp(170., 310.);
                let k = (t / 0.24).min((5.5 - t) / 0.28).clamp(0., 1.);
                let x = screen.right() - width - 11. + (width + 18.) * (1. - k).powi(3);
                let r = Rect::from_min_size(pos2(x, screen.top() + 12.), vec2(width, 64.));
                let p =
                    ctx.layer_painter(LayerId::new(egui::Order::Tooltip, Id::new("support-popup")));
                p.rect_filled(r.translate(vec2(3., 4.)), 0., Color32::BLACK);
                p.rect_filled(r, 0., Color32::from_gray(135));
                p.rect_filled(r.shrink(2.), 0., Color32::from_gray(16));
                p.rect_filled(r.shrink(5.), 0., Color32::from_gray(32));
                for (y, row) in [
                    0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000,
                ]
                .into_iter()
                .enumerate()
                {
                    for col in 0..7 {
                        if row & (1 << col) != 0 {
                            p.rect_filled(
                                Rect::from_min_size(
                                    r.min + vec2(15. + col as f32 * 4., 20. + y as f32 * 4.),
                                    Vec2::splat(4.),
                                ),
                                0.,
                                Color32::WHITE,
                            );
                        }
                    }
                }
                let p = p.with_clip_rect(r.shrink(4.));
                p.text(
                    r.min + vec2(54., 21.),
                    Align2::LEFT_CENTER,
                    "Donation received",
                    FontId::monospace(13.),
                    Color32::WHITE,
                );
                p.text(
                    r.min + vec2(54., 43.),
                    Align2::LEFT_CENTER,
                    format!("{}  Thank you!", rp(value)),
                    FontId::monospace(12.),
                    Color32::from_gray(213),
                );
                p.rect_filled(
                    Rect::from_min_size(
                        r.left_bottom() + vec2(4., -5.),
                        vec2((width - 8.) * (1. - t / 5.5), 2.),
                    ),
                    0.,
                    Color32::WHITE,
                );
                ctx.request_repaint_after(Duration::from_millis(if k < 1. { 16 } else { 80 }));
            }
        }
        if !self.open {
            return;
        }
        let mut close = false;
        let result = egui::Modal::new(Id::new("ruforma donations")).show(ctx, |ui| {
            ui.spacing_mut().interact_size.y = 36.;
            ui.set_width((screen.width() - 56.).clamp(180., 363.));
            ui.horizontal(|ui| {
                ui.heading("Donate");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
            ui.separator();
            ScrollArea::vertical()
                .max_height((screen.height() - 114.).max(96.))
                .show(ui, |ui| {
                    if let Some((o, qr)) = &self.current {
                        ui.vertical_centered(|ui| {
                            if o.test {
                                ui.colored_label(crate::theme::HOT, "SANDBOX · Test only");
                            }
                            ui.strong(format!("QRIS  ·  {}", rp(o.total)));
                            ui.small(format!(
                                "{} donation + {} unique code",
                                rp(o.requested),
                                rp(o.total - o.requested)
                            ));
                            let side = (screen.height() - 204.)
                                .clamp(170., 285.)
                                .min(ui.available_width() - 22.);
                            Frame::new()
                                .fill(Color32::WHITE)
                                .inner_margin(10.)
                                .show(ui, |ui| {
                                    ui.image((qr.id(), Vec2::splat(side)));
                                });
                            ui.small(
                                "IMO Productions  /  Check the recipient and pay the exact total.",
                            );
                            ui.hyperlink_to(
                                "Open this QR in KiPay",
                                format!("{CHECKOUT}?trx={}", o.id),
                            );
                            ui.label(&self.message);
                            ui.small(&o.id);
                        });
                        if ui
                            .add_enabled(self.rx.is_none(), Button::new("Change amount"))
                            .clicked()
                        {
                            self.current = None;
                            self.check = None;
                            self.message.clear();
                        }
                    } else if self.finished {
                        ui.label(&self.message);
                        if ui.button("Done").clicked() {
                            *self = Self::default();
                            close = true;
                        }
                    } else if self.rx.is_some() {
                        ui.spinner();
                        ui.label("Creating your QRIS code…");
                    } else {
                        ui.strong("Support RuForma Studio");
                        ui.label("IMO Productions  /  Optional QRIS donation");
                        ui.small("Choose an amount. Only your wallet can approve a payment.");
                        ui.add_space(6.);
                        ui.horizontal_wrapped(|ui| {
                            for n in [1000u64, 5000, 10000, 25000] {
                                if ui
                                    .selectable_label(amount(&self.input) == Some(n), rp(n))
                                    .clicked()
                                {
                                    self.input = n.to_string();
                                }
                            }
                        });
                        ui.add(
                            TextEdit::singleline(&mut self.input)
                                .char_limit(8)
                                .hint_text("Amount in IDR")
                                .desired_width(f32::INFINITY),
                        );
                        ui.small("Rp1.000 to Rp10.000.000. KiPay adds a unique code to the total.");
                        let n = amount(&self.input);
                        if ui
                            .add_enabled(
                                n.is_some(),
                                Button::new("Generate QRIS")
                                    .min_size(vec2(ui.available_width(), 38.)),
                            )
                            .clicked()
                        {
                            if let Some(n) = n {
                                self.message.clear();
                                self.submit(ctx, n, None);
                            }
                        }
                        if !self.message.is_empty() {
                            ui.label(&self.message);
                            ui.hyperlink_to("Open KiPay checkout", CHECKOUT);
                        }
                        if ui.button("Close without paying").clicked() {
                            close = true;
                        }
                    }
                });
        });
        if close || result.should_close() {
            self.open = false;
        }
    }
}
#[test]
fn studio_donation_order() {
    assert_eq!(amount("1000"), Some(1000));
    assert_eq!(rp(10123), "Rp10.123");
    for bad in ["999", "10000001", "1.000", "-1000", ""] {
        assert_eq!(amount(bad), None);
    }
    let mut v = serde_json::json!({"trx_id":"SBX-001","note":NOTE,"requested_amount":10000,"amount":10123,"unique_code":123});
    assert!(order(&v, 10000, NOTE).is_ok());
    assert!(order(&v, 5000, NOTE).is_err());
    assert!(order(&v, 10000, "forma-donate").is_err());
    v["trx_id"] = "../wrong".into();
    assert!(order(&v, 10000, NOTE).is_err());
}

#[test]
fn studio_donation_confirmation() {
    let data = serde_json::json!({"trx_id":"QRIS-001","note":NOTE,"requested_amount":10000,"amount":10123,"unique_code":123,"mode":"production"});
    let mut o = order(&data, 10000, NOTE).unwrap();
    assert!(confirmed(&o, "paid"));
    for status in ["expired", "cancelled", "pending", "unknown"] {
        assert!(!confirmed(&o, status))
    }
    o.test = true;
    assert!(!confirmed(&o, "paid"));
}
