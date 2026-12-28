//! Loading screen and main menu.
use crate::theme::*;
use egui::*;
use egui_phosphor::regular as ph;

/// The logo as a soft cloth: strands stream in from the tail and keep drifting, the head holds still.
pub fn logo(p: &Painter, tex: TextureId, r: Rect, reveal: f32, time: f32, tint: Color32) {
    const N: usize = 26;
    let mut m = Mesh::with_texture(tex);
    for y in 0..=N {
        for x in 0..=N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let along = u * 0.72 + (1.0 - v) * 0.28;
            let k = ease(((reveal * 1.45 - along) / 0.45).clamp(0.0, 1.0));
            let loose = (1.0 - along).powi(2);
            let s = r.width();
            let wave = (time * 1.9 + u * 5.0 + v * 3.0).sin() * 0.016 * loose * s;
            let off = vec2(-(1.0 - k) * s * 0.38, (1.0 - k) * s * 0.16 + (1.0 - k) * (time * 4.0 + v * 9.0).sin() * s * 0.05);
            m.colored_vertex_tex(r.min + vec2(u, v) * r.size() + off + vec2(wave * 0.4, wave), pos2(u, v), fade(tint, k));
        }
    }
    let w = N as u32 + 1;
    for y in 0..N as u32 {
        for x in 0..N as u32 {
            let i = y * w + x;
            m.add_triangle(i, i + 1, i + w);
            m.add_triangle(i + 1, i + w + 1, i + w);
        }
    }
    p.add(m);
}
trait V { fn colored_vertex_tex(&mut self, p: Pos2, uv: Pos2, c: Color32); }
impl V for Mesh { fn colored_vertex_tex(&mut self, pos: Pos2, uv: Pos2, color: Color32) { self.vertices.push(epaint::Vertex { pos, uv, color }); } }

/// The Forma Studio picture behind the loading screen and menu. Returns where it was drawn.
fn backdrop(ui: &Ui, tint: Color32) -> Rect {
    let id = Id::new("backdrop");
    let tex = ui.ctx().data(|d| d.get_temp::<TextureHandle>(id)).unwrap_or_else(|| {
        let im = image::load_from_memory(include_bytes!("../assets/bg.jpg")).unwrap().thumbnail(1536, 1536).into_rgba8();
        let t = ui.ctx().load_texture("backdrop", ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], &im), TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    let r = ui.max_rect();
    let aspect = tex.size_vec2().x / tex.size_vec2().y;
    // Fill the screen, but never so far that a tall phone cuts off the name.
    let w = r.width().max(r.height() * aspect).min(r.width() / 0.74);
    let h = w / aspect;
    let x = (r.center().x - w * 0.536).clamp((r.right() - w).min(r.left()), r.left());
    let y = r.top() - (h - r.height()).max(0.0) * 0.5;
    let to = Rect::from_min_size(pos2(x, y), vec2(w, h));
    ui.painter().image(tex.id(), to, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), tint);
    to
}
/// Soft round light.
fn glow(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, col);
    const N: u32 = 28;
    // Two rings give a rounder falloff than one straight ramp.
    for (k, a) in [(0.45, 0.32), (1.0, 0.0)] { for i in 0..N { m.colored_vertex(c + Vec2::angled(i as f32 / N as f32 * std::f32::consts::TAU) * r * k, fade(col, a)); } }
    for i in 0..N { let j = (i + 1) % N; m.add_triangle(0, 1 + i, 1 + j); m.add_triangle(1 + i, 1 + N + i, 1 + j); m.add_triangle(1 + j, 1 + N + i, 1 + N + j); }
    p.add(m);
}

pub const LOAD_TIME: f32 = 8.8;
pub fn loading(ui: &mut Ui, _tex: TextureId, t: f32, done: f32, seen: bool) -> bool {
    let r=ui.max_rect();
    let p=ui.painter();
    let smooth=|x:f32| {let v=x.clamp(0.,1.); v*v*(3.-2.*v)};
    p.rect_filled(r,0.,Color32::from_gray((255.*smooth(t/1.85)) as u8));
    let id=Id::new("imo-intro");
    let tex=ui.ctx().data(|d|d.get_temp::<TextureHandle>(id)).unwrap_or_else(||{
        let im=image::load_from_memory(include_bytes!("../assets/imo.webp")).unwrap().thumbnail(512,512).to_rgba8();
        let tex=ui.ctx().load_texture("IMO",ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],&im),TextureOptions::LINEAR);
        ui.ctx().data_mut(|d|d.insert_temp(id,tex.clone()));tex
    });
    let c=r.center();
    let k=r.width().min(r.height());
    let a=smooth((t-1.7)/1.15)*(1.-smooth((t-3.65)/0.95));
    if a>0. {p.image(tex.id(),Rect::from_center_size(c,Vec2::splat(k*(0.39+0.04*smooth(t/4.6)))),Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),fade(Color32::WHITE,a));}
    if t>=4.6 {
        let a=smooth((t-4.6)/0.28);
        let n=1+(29999.*smooth((t-4.85)/2.4)) as u32;
        let label=if n==30000 {"30,000+".to_owned()} else if n>=1000 {format!("{},{:03}",n/1000,n%1000)} else {n.to_string()};
        let sz=(k*0.17).min(104.);
        let at=c-vec2(0.,sz*0.28);
        glow(p,at,sz*2.6,fade(Color32::from_rgba_unmultiplied(25,255,115,65),a));
        for dir in 0..12 {p.text(at+Vec2::angled(dir as f32*0.524)*3.,Align2::CENTER_CENTER,label.as_str(),wide(sz),fade(Color32::from_rgba_unmultiplied(0,255,96,18),a));}
        p.text(at,Align2::CENTER_CENTER,label,wide(sz),fade(Color32::from_rgb(0,161,77),a));
        p.text(c+vec2(0.,sz*0.58),Align2::CENTER_CENTER,"People Waiting",bold(sz*0.37),fade(Color32::from_rgb(19,21,27),a));
    }
    if seen {p.text(r.right_bottom()-vec2(20.,18.),Align2::RIGHT_BOTTOM,"Tap to skip",font(14.),Color32::GRAY);}
    ui.ctx().request_repaint();
    t>=LOAD_TIME && done>=1.
}

#[derive(Clone, PartialEq, Debug)]
pub enum MenuAct { New(Start), Open, Import, Recent(String), Link, About, Update, Quit }
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)]
pub enum Start { Cube, Empty, Sculpt, Vfx, Dummy }

pub fn menu(ui: &mut Ui, tex: TextureId, t: f32, recent: &[String]) -> Option<MenuAct> {
    let r = ui.max_rect();
    let p = ui.painter().clone();
    p.rect_filled(r, 0.0, BG);
    backdrop(ui, fade(Color32::from_gray(64), ease(t / 1.4)));
    glow(&p,r.center()+vec2(-r.width()*0.32,16.0*t.sin()),r.width()*0.54,Color32::from_rgba_unmultiplied(221,8,30,100));
    glow(&p,r.right_center(),r.width()*0.6,Color32::from_rgba_unmultiplied(151,0,20,103));
    for i in 1..42 {
        let f=i as f32;
        let pos=r.min+vec2(r.width()*(f*0.618+t*0.006).fract(),r.height()*(1.-(f*0.423+t*(0.016+0.002*(f%7.))).fract()));
        p.circle_filled(pos,1.+f%2.,Color32::from_rgba_unmultiplied(255,42,57,90));
    }
    let narrow = r.width() < 520.0;
    let low = r.height() < 480.0;
    let mut out = None;
    let enter = |i: f32| ease((t - i * 0.05) / 0.45);
    let button = |ui: &mut Ui, rc: Rect, id: &str| {
        let q = ui.interact(rc, ui.id().with(id), Sense::click());
        if q.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        q
    };
    let pad = if narrow { 12.0 } else { 24.0 };
    let width = (r.width() - 2.0 * pad).min(1050.0);
    let x = r.center().x - width * 0.5;
    let top = r.top() + 30.0;
    let red = Color32::from_rgb(255, 47, 65);
    let header = Rect::from_min_size(r.min, vec2(r.width(), 60.0));
    p.rect_filled(header, 0.0, Color32::from_rgb(6,6,7));
    logo(&p, tex, Rect::from_center_size(pos2(x+20.0,top),Vec2::splat(40.0)),1.0,0.0,TEXT);
    let labels = width > 690.0;
    if width > 405.0 {
        p.text(pos2(x+48.0,top),Align2::LEFT_CENTER,"RuForma Studio",bold(if labels {18.0} else {14.0}),TEXT);
    }
    let actions = [(ph::FOLDER_OPEN,"Open",MenuAct::Open),(ph::DOWNLOAD_SIMPLE,"Import",MenuAct::Import),(ph::PLUGS_CONNECTED,"AI",MenuAct::Link),(ph::INFO,"Terms",MenuAct::About),(ph::ARROWS_CLOCKWISE,"Update",MenuAct::Update),(ph::POWER,"Quit",MenuAct::Quit)];
    let n = if crate::files::MOBILE {5} else {6};
    let stride = if labels { ((width-225.0)/n as f32).min(96.0) } else { ((width-48.0)/n as f32).min(42.0) };
    for (i,(icon,title,action)) in actions.into_iter().take(n).enumerate() {
        let b = Rect::from_min_size(pos2(x+width-stride*(n-i) as f32,top-20.0),vec2(stride-3.0,40.0));
        let q = button(ui,b,title).on_hover_text(title);
        if q.hovered() || i==0 { p.rect_filled(b,7.0,if i==0 {Color32::from_rgb(177,19,36)} else {HOVER}); }
        glyph(&p, if labels { b.left_center()+vec2(16.0,0.0) } else {b.center()},icon,19.0,TEXT);
        if labels { p.text(b.left_center()+vec2(31.0,0.0),Align2::LEFT_CENTER,title,font(12.0),TEXT); }
        if q.clicked() { out=Some(action); }
    }
    let bottom = r.bottom()-if low {56.0} else {72.0};
    let columns = width > 680.0 && !recent.is_empty();
    let body_w = if columns { width*0.62 } else { width.min(740.0) };
    let left = if columns {x} else {r.center().x-body_w*0.5};
    let h = (bottom-header.bottom()).max(60.0);
    let y = header.bottom()+((h-290.0)*0.35).max(0.0)+if low {36.0} else {52.0};
    p.text(pos2(left,y-21.0),Align2::LEFT_CENTER,"CREATE  /  NEW PROJECT",bold(if low {16.0} else {21.0}),TEXT);
    let cw = (body_w-12.0)*0.5;
    let reserve = if !columns && !recent.is_empty() && h>200.0 {72.0} else {0.0};
    let ch = (bottom-y-12.0-reserve).clamp(52.0,220.0);
    for (i,(st,title,caption)) in [(Start::Empty,"Empty scene","Build from scratch"),(Start::Dummy,"Dummy scene","Start with a character")].into_iter().enumerate() {
        let b = Rect::from_min_size(pos2(left+i as f32*(cw+12.0),y),vec2(cw,ch));
        let q = button(ui,b,title);
        let b=if q.is_pointer_button_down_on(){b.shrink(3.)}else if q.hovered(){b.expand(2.)}else{b};
        let accent = if i==0 {red} else {Color32::from_rgb(255,85,98)};
        p.rect_filled(b,12.0,if q.hovered() {HOVER} else if i==0 {Color32::from_rgb(33,10,14)} else {Color32::from_rgb(19,16,18)});
        p.rect_stroke(b,12.0,Stroke::new(1.0,if q.hovered() {accent} else {LINE}),StrokeKind::Inside);
        let clip = p.with_clip_rect(b.shrink(2.0));
        if ch>75.0 { art(&clip,st,b.center()-vec2(0.0,18.0),((ch-52.0)*0.24).min(cw*0.16),t*0.52,enter(i as f32),0.0); }
        let sub = ch>112.0 && cw>165.0;
        let row = b.left_bottom()+vec2(12.0,if sub {-37.0} else {-21.0});
        clip.text(row,Align2::LEFT_CENTER,title,bold(if cw<180.0 {12.0} else {16.0}),TEXT);
        if sub {clip.text(row+vec2(0.0,19.0),Align2::LEFT_CENTER,caption,font(11.5),DIM);}
        if cw>170.0 {glyph(&clip,pos2(b.right()-21.0,row.y),ph::PLUS,19.0,accent);}
        if q.clicked() { out=Some(MenuAct::New(st)); }
    }
    let rx = if columns {left+body_w+24.0} else {left};
    let ry = if columns {y} else {y+ch+40.0};
    if !recent.is_empty() && ry+32.0<=bottom {
        p.text(pos2(rx,ry-20.0),Align2::LEFT_CENTER,"Recent",bold(16.0),TEXT);
        for (i,f) in recent.iter().take(5).enumerate() {
            let b=Rect::from_min_size(pos2(rx,ry+i as f32*38.0),vec2(if columns {x+width-rx} else {body_w},32.0));
            if b.bottom()>bottom {break;}
            let q=button(ui,b,f);
            p.rect_filled(b,6.0,if q.hovered(){HOVER}else{PANEL});
            let name=std::path::Path::new(f).file_stem().and_then(|s|s.to_str()).unwrap_or(f);
            p.with_clip_rect(b).text(b.left_center()+vec2(10.0,0.0),Align2::LEFT_CENTER,name,font(13.0),TEXT);
            if q.clicked(){out=Some(MenuAct::Recent(f.clone()));}
        }
    }
    p.rect_filled(Rect::from_min_max(pos2(r.left(),bottom),r.max),0.0,Color32::from_rgb(6,6,7));
    let apps: [(&str,&str,&[u8]);2] = [
        ("Roblox Studio","https://github.com/imnotnathan99-dev/IMO-Studio",include_bytes!("../assets/studio.webp")),
        ("IMO","https://discord.gg/RjJZKQFVKd",include_bytes!("../assets/imo.webp"))
    ];
    let span=width.min(336.0);
    for (i,(title,url,bytes)) in apps.into_iter().enumerate() {
        let id=Id::new(("app-logo",title));
        let texture=ui.ctx().data(|d|d.get_temp::<TextureHandle>(id)).unwrap_or_else(|| {
            let im=image::load_from_memory(bytes).unwrap().thumbnail(128,128).to_rgba8();
            let h=ui.ctx().load_texture(title,ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],&im),TextureOptions::LINEAR);
            ui.ctx().data_mut(|d|d.insert_temp(id,h.clone()));
            h
        });
        let b=Rect::from_min_size(pos2(r.center().x-span*0.5+span*0.60*i as f32,bottom+5.0),vec2(span*(if i==0 {0.6} else {0.4})-4.0,r.bottom()-bottom-10.0));
        let q=button(ui,b,title).on_hover_text(url);
        if q.hovered(){p.rect_filled(b,9.0,HOVER);}
        let icon=Rect::from_center_size(b.left_center()+vec2(26.0,0.0),Vec2::splat(if low {36.0} else {44.0}));
        p.image(texture.id(),icon,Rect::from_min_max(Pos2::ZERO,pos2(1.0,1.0)),Color32::WHITE);
        p.with_clip_rect(b).text(b.left_center()+vec2(54.0,0.0),Align2::LEFT_CENTER,title,font(if width<320.0 {11.0} else {14.0}),TEXT);
        if q.clicked(){ui.ctx().open_url(OpenUrl {url:url.to_owned(),new_tab:true});}
    }
    ui.ctx().request_repaint();
    out
}

/// Small lit solids for the cards.
fn art(p: &Painter, s: Start, c: Pos2, k: f32, t: f32, a: f32, hot: f32) {
    use crate::prims::*;
    let show = |pr: Prim, o: PrimOpts, c: Pos2, k: f32, t: f32, base: [f32; 3], wire: f32| {
        let m = build(pr, &o);
        let (sn, cs) = t.sin_cos();
        let turn = |v: glam::Vec3| glam::Vec3::new(v.x * cs - v.y * sn, v.x * sn + v.y * cs, v.z);
        let q: Vec<glam::Vec3> = m.pos.iter().map(|v| turn(*v)).collect();
        // Seen from the front and a little above.
        let flat = |v: glam::Vec3| c + vec2(v.x, -v.z * 0.93 - v.y * 0.37) * k;
        let (eye, sun) = (glam::Vec3::new(0.0, -0.93, 0.37), glam::Vec3::new(-0.55, -0.6, 0.75).normalize());
        let mut mesh = Mesh::default();
        let mut lines = vec![];
        for f in &m.faces {
            let l: Vec<glam::Vec3> = f.v.iter().map(|v| q[*v as usize]).collect();
            if l.len() < 3 { continue; }
            let n = (0..l.len()).map(|i| l[i].cross(l[(i + 1) % l.len()])).sum::<glam::Vec3>().normalize_or_zero();
            let rim = n.dot(eye);
            if rim <= 0.0 { continue; }
            let lit = 0.16 + 0.84 * n.dot(sun).max(0.0);
            // Warm light wraps the edges when the card is live.
            let edge = (1.0 - rim).powi(3) * (0.18 + hot * 0.9);
            let ch = |i: usize, h: f32| ((base[i] * lit + h * edge).min(1.0) * 255.0) as u8;
            let col = fade(Color32::from_rgb(ch(0, 1.0), ch(1, 0.55), ch(2, 0.25)), a);
            let b = mesh.vertices.len() as u32;
            for v in &l { mesh.colored_vertex(flat(*v), col); }
            for i in 2..l.len() as u32 { mesh.add_triangle(b, b + i - 1, b + i); }
            for i in 0..l.len() { lines.push([flat(l[i]), flat(l[(i + 1) % l.len()])]); }
        }
        p.add(mesh);
        for l in lines { p.line_segment(l, Stroke::new(1.0, fade(mix(Color32::WHITE, HOT, hot * 0.5), a * wire))); }
    };
    let d = |p: Prim| p.defaults();
    match s {
        // A little standing figure.
        Start::Dummy => {
            let col = fade(Color32::from_rgb(238, 190, 40), a);
            let at = |x: f32, y: f32| c + vec2(x, y) * k;
            p.circle_filled(at(0.0, -0.95), k * 0.26, col);
            for (from, to, w) in [((0.0, -0.55), (0.0, 0.15), 0.46), ((-0.3, -0.5), (-0.62, 0.2), 0.16), ((0.3, -0.5), (0.62, 0.2), 0.16), ((-0.14, 0.2), (-0.26, 1.05), 0.2), ((0.14, 0.2), (0.26, 1.05), 0.2)] {
                p.line_segment([at(from.0, from.1), at(to.0, to.1)], Stroke::new(w * k, col));
            }
        }
        Start::Cube => show(Prim::Cube, d(Prim::Cube), c, k * 0.86, t + 0.5, [0.80; 3], 0.55),
        Start::Sculpt => show(Prim::IcoSphere, PrimOpts { seg: 4, ..d(Prim::IcoSphere) }, c, k * 1.12, t, [0.80, 0.62, 0.54], 0.045),
        Start::Vfx => {
            // The real thing, drawn small.
            let mut l = vec![];
            crate::vfx::preset("Fire").unwrap().at(t as f64 * 2.9 + 2.0, glam::Vec3::ZERO, glam::Quat::IDENTITY, 1.0, &mut l);
            for q in &l { if q.look != crate::vfx::Look::Smoke { let [r, g, b, o] = q.col; let v = Color32::from_rgba_premultiplied((r * o * 110.0) as u8, (g * o * 110.0) as u8, (b * o * 110.0) as u8, 0); glow(p, c + vec2(q.pos.x, 0.75 - q.pos.z) * k * 1.05, (q.size * k * 0.85).max(1.5), fade(v, a)); } }
        }
        Start::Empty => { let n = c + vec2(0.0, k * 0.3); for (v, col) in [(glam::Vec3::X, AXIS[0]), (glam::Vec3::Y, AXIS[1]), (glam::Vec3::Z, AXIS[2])] { let (sn, cs) = (t + 0.5).sin_cos(); let v = glam::Vec3::new(v.x * cs - v.y * sn, v.x * sn + v.y * cs, v.z); let e = n + vec2(v.x, -v.z * 0.93 - v.y * 0.37) * k * 1.25; p.line_segment([n, e], Stroke::new(2.0, fade(col, a))); p.circle_filled(e, 4.0, fade(col, a)); } p.circle_filled(n, 3.0, fade(Color32::WHITE, a)); }
    }
}
