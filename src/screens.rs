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

#[derive(Default)]
pub struct Starters {
    pub plain: bool,
    frames: Option<[std::sync::Arc<crate::render::Frame>; 2]>,
}
impl Starters {
    pub fn clear(&mut self) { self.frames=None; }
    fn preview(&mut self, index:usize, p:&Painter, rect:Rect, rd:&Option<std::sync::Arc<std::sync::Mutex<crate::render::Renderer>>>) {
        use egui_glow::glow::HasContext;
        let Some(rd)=rd.clone() else {return};
        let plain=self.plain;
        let frames=self.frames.get_or_insert_with(|| [Start::Empty,Start::Dummy].map(|start| {
            let mut ed=crate::editor::Editor::new(crate::starter(start));
            ed.scene.sky.plain=plain;
            ed.grid=false;
            if start==Start::Dummy {
                if let Ok(objects)=crate::io::dummy() {ed.insert(objects,"Dummy",Some(2.));}
                ed.sel.clear();
                ed.cam.view(-1.23,0.13);
                ed.frame_all();
                for _ in 0..80 { if !ed.cam.tick(0.05) {break;} }
                ed.cam.dist*=0.91;
            } else {
                ed.cam.pitch=0.14;
                ed.cam.dist=14.;
            }
            std::sync::Arc::new(ed.frame())
        }));
        let frame=frames[index].clone();
        let scale=p.ctx().pixels_per_point();
        let r=Rect::from_min_size(pos2((rect.min.x*scale).round()/scale,(rect.min.y*scale).round()/scale),vec2((rect.width()*scale).floor()/scale,(rect.height()*scale).floor()/scale));
        p.add(egui::PaintCallback{rect:r,callback:std::sync::Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
            let v=info.viewport_in_pixels();
            let target=painter.intermediate_fbo().or_else(||unsafe {painter.gl().get_parameter_framebuffer(egui_glow::glow::DRAW_FRAMEBUFFER_BINDING)});
            rd.lock().unwrap().paint(painter.gl(),&frame,[v.left_px,v.from_bottom_px,v.width_px,v.height_px],target);
        }))});
    }
}

pub fn menu(ui: &mut Ui, tex: TextureId, t: f32, recent: &[String], cards:&mut Starters, rd:&Option<std::sync::Arc<std::sync::Mutex<crate::render::Renderer>>>) -> Option<MenuAct> {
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
    let y = header.bottom()+((h-290.0)*0.35).max(0.0)+if low {42.0} else {52.0};
    if body_w>325. {
        p.text(pos2(left,y-23.),Align2::LEFT_CENTER,"New project",bold(if low {16.} else {20.}),TEXT);
    }
    let sw=if body_w>325. { (body_w*0.23).clamp(78.,116.) } else { (body_w-6.)*0.5 };
    for (i,(plain,title)) in [(true,"Default"),(false,"Unreal")].into_iter().enumerate() {
        let rect=Rect::from_min_size(pos2(left+body_w-sw-(1-i) as f32*(sw+6.),y-40.),vec2(sw,33.));
        let q=button(ui,rect,title);
        if q.clicked() && cards.plain!=plain { cards.plain=plain; cards.clear(); }
        let on=cards.plain==plain;
        p.rect_filled(rect,6.,if on {RED} else if q.hovered(){HOVER}else{PANEL});
        p.text(rect.center(),Align2::CENTER_CENTER,title,bold(13.),Color32::WHITE);
    }
    let cw = (body_w-12.0)*0.5;
    let reserve = if !columns && !recent.is_empty() && h>200.0 {72.0} else {0.0};
    let ch = (bottom-y-12.0-reserve).clamp(52.0,220.0);
    for (i,(st,title,caption)) in [(Start::Empty,"Empty baseplate","Build from scratch"),(Start::Dummy,"Start with dummy","Character ready to pose")].into_iter().enumerate() {
        let b = Rect::from_min_size(pos2(left+i as f32*(cw+12.0),y),vec2(cw,ch));
        let q = button(ui,b,title);
        let accent = if i==0 {red} else {Color32::from_rgb(255,85,98)};
        p.rect_filled(b,12.0,if q.hovered() {HOVER} else if i==0 {Color32::from_rgb(33,10,14)} else {Color32::from_rgb(19,16,18)});
        p.rect_stroke(b,12.0,Stroke::new(1.0,if q.hovered() {accent} else {LINE}),StrokeKind::Inside);
        let clip = p.with_clip_rect(b.shrink(2.0));
        let sub = ch>135.0 && cw>190.0;
        let preview=Rect::from_min_max(b.min+vec2(4.,4.),b.max-vec2(4.,if sub {55.}else{39.}));
        if preview.height()>6. { cards.preview(i,&clip,preview,rd); }
        let row = b.left_bottom()+vec2(12.0,if sub {-37.0} else {-21.0});
        clip.text(row,Align2::LEFT_CENTER,title,bold(if cw<190.0 {11.0} else {15.0}),TEXT);
        if sub {clip.text(row+vec2(0.0,19.0),Align2::LEFT_CENTER,caption,font(11.5),DIM);}
        if cw>205.0 {glyph(&clip,pos2(b.right()-21.0,row.y),ph::PLUS,19.0,accent);}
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

