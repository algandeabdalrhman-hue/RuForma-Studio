//! The bars across the top of the editor: menus, tabs, then a ribbon of big tools.
use super::*;

enum Item { Cmd(C, &'static str), Tool(Tool, &'static str), Sep }
use Item::{Cmd, Sep, Tool as T};

const TABS: [&str; 5] = ["Building", "Animate", "Texturix", "Importing", "Organizing"];

impl App {
    pub(crate) fn ribbon(&mut self, ctx: &Context, act: &mut Option<C>) {
        let flat = |x: i8| egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(x, 0));
        let short = ctx.screen_rect().height() < 480.0;
        let id = Id::new("ribbon tab");
        let saved = ctx.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
        let tab = if self.ed.anim {1} else if saved==1 {0} else {saved.min(4)};

        TopBottomPanel::top("menus").exact_height(if short { 30.0 } else { 34.0 }).frame(flat(8)).show_separator_line(false).show(ctx, |ui| ui.horizontal_centered(|ui| {
            let (r, s) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
            screens::logo(ui.painter(), self.logo.id(), r.expand(2.0), 1.0, 0.0, Color32::WHITE);
            if s.on_hover_text("Main menu").clicked() { *act = Some(C::Menu); }
            { let w = &mut ui.visuals_mut().widgets; for w in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] { w.bg_stroke = Stroke::NONE; } w.inactive.weak_bg_fill = Color32::TRANSPARENT; }
            for m in ["File", "Edit", "Add", "View"] { ui.menu_button(m, |ui| self.menu_items(ui, m, act)); }
            ui.menu_button("Window", |ui| {
                if ui.button("Explorer and Properties").clicked() { *act = Some(C::Panel); ui.close_menu(); }
                if ui.button("UV editor").clicked() { *act = Some(C::UvWin); ui.close_menu(); }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard shortcuts").clicked() { *act = Some(C::Keys); ui.close_menu(); }
                if ui.button("Terms and copyright").clicked() { about::open(ui.ctx()); ui.close_menu(); }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = self.ed.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or("Untitled".into());
                ui.add(Label::new(RichText::new(name).color(DIM)).truncate());
            });
        }));

        TopBottomPanel::top("tabs row").exact_height(if short { 32.0 } else { 38.0 }).frame(flat(8)).show_separator_line(false).show(ctx, |ui| ui.horizontal_centered(|ui| {
            for (g, c, t) in [(ph::ARROW_U_UP_LEFT, C::Undo, "Undo"), (ph::ARROW_U_UP_RIGHT, C::Redo, "Redo")] { if icon(ui, g, false, 30.0, t).clicked() { *act = Some(c); } }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary(ui, "Export").clicked() { *act = Some(C::Export); }
                for (g, c, t) in [(ph::PLUGS_CONNECTED, C::Link, "Connect an AI")] { if icon(ui, g, false, 30.0, t).clicked() { *act = Some(c); } }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ScrollArea::horizontal().id_salt("tabs scroll").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (i, n) in TABS.iter().enumerate() {
                            let (r, s) = ui.allocate_exact_size(vec2(98.0, if short { 30.0 } else { 34.0 }), Sense::click());
                            let on = i == tab;
                            if on { ui.painter().rect_filled(r, 4.0, RAISED); ui.painter().hline(r.x_range(), r.bottom() - 1.0, Stroke::new(3.0, Color32::from_rgb(92,173,255))); }
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, n, font(13.5), if on || s.hovered() { Color32::WHITE } else { DIM });
                            s.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, *n));
                            if s.clicked() { self.pick_tab(i); ctx.data_mut(|d| d.insert_temp(id, i)); }
                        }
                    }));
                });
            });
        }));

        let items: Vec<Item> = match tab {
            1 => vec![Cmd(C::AddKey,"Key"),Cmd(C::Attach,"Attach"),Cmd(C::Detach,"Detach"),Cmd(C::Record,"Record"),Sep,Cmd(C::Sfx,"Audio"),Cmd(C::FrameSel,"Focus")],
            2 => vec![Cmd(C::ShadeM,"Material"),Cmd(C::UvWin,"UV layout"),Cmd(C::Checker,"Checker"),Cmd(C::Tab,"Edit"),Sep,Cmd(C::UvSmart,"Unwrap"),Cmd(C::UvBox,"Box UV"),Cmd(C::UvCyl,"Cylinder"),Cmd(C::UvSphere,"Sphere"),Cmd(C::UvView,"Project")],
            3 => vec![Cmd(C::Import,"Model"),Cmd(C::AddRef,"Reference"),Cmd(C::Open,"Project"),Cmd(C::Sfx,"Audio"),Sep,Cmd(C::Link,"AI link"),Cmd(C::SaveAs,"Save as"),Cmd(C::Export,"Export")],
            4 => vec![Cmd(C::Panel,"Panels"),Cmd(C::All,"Select all"),Cmd(C::None,"Clear"),Cmd(C::Hide,"Hide"),Cmd(C::Unhide,"Reveal"),Sep,Cmd(C::Join,"Join"),Cmd(C::SepLoose,"Separate"),Cmd(C::Dup,"Duplicate"),Cmd(C::Delete,"Delete"),Cmd(C::FrameAll,"Frame all")],
            _ => match if self.ed.vfx {4} else {match self.ed.mode {Mode::Edit=>2,Mode::Sculpt=>3,_=>0}} {
            0 => vec![T(Tool::Select, "Select"), T(Tool::Move, "Move"), T(Tool::Scale, "Scale"), T(Tool::Rotate, "Rotate"), Sep, Cmd(C::Tab,"Edit"), Cmd(C::Sculpt,"Sculpt"), Cmd(C::Vfx,"VFX"), Cmd(C::Snap, "Snap"), Cmd(C::Grid, "Grid"), Sep, Cmd(C::AddMenu, "Part"), Cmd(C::Dup, "Copy"), Cmd(C::Delete, "Delete"), Sep, Cmd(C::Import, "Import"), Cmd(C::Export, "Export")],
            1 => vec![Cmd(C::Join, "Join"), Cmd(C::SepLoose, "Separate"), Cmd(C::Smooth, "Smooth"), Cmd(C::Flat, "Flat"), Sep, Cmd(C::Union, "Union"), Cmd(C::Sub, "Subtract"), Cmd(C::Inter, "Intersect"), Sep, Cmd(C::ApplyMods, "Apply"), Cmd(C::OriginCenter, "Center")],
            2 => vec![Cmd(C::SV, "Points"), Cmd(C::SE, "Edges"), Cmd(C::SF, "Faces"), Sep, Cmd(C::Extrude, "Extrude"), Cmd(C::Inset, "Inset"), Cmd(C::Bevel, "Bevel"), Cmd(C::Loop, "Loop cut"), Cmd(C::Knife, "Knife"), Cmd(C::Subdivide, "Divide"), Cmd(C::Bridge, "Bridge"), Cmd(C::Fill, "Fill"), Cmd(C::MergeC, "Merge"), Cmd(C::FlipN, "Flip")],
            3 => vec![Cmd(C::Remesh, "Remesh"), Cmd(C::Smooth, "Smooth"), Cmd(C::Flat, "Flat")],
            4 => vec![Cmd(C::AddMenu, "Add"), Cmd(C::FxPlay, "Play"), Cmd(C::ObjMode, "Object")],
            5 => vec![Cmd(C::AddKey, "Key"), Cmd(C::Attach, "Attach"), Cmd(C::Detach, "Detach"), Cmd(C::Record, "Record")],
            _ => vec![Cmd(C::Front, "Front"), Cmd(C::Right, "Right"), Cmd(C::Top, "Top"), Cmd(C::FrameSel, "Focus"), Cmd(C::FrameAll, "All"), Sep, Cmd(C::Ortho, "Ortho"), Cmd(C::Xray, "X-ray"), Cmd(C::Wire, "Wires"), Cmd(C::Grid, "Grid"), Sep, Cmd(C::ObjMode, "Object"), Cmd(C::Panel, "Panels")],
        }};
        let h = if short { 50.0 } else { 62.0 };
        TopBottomPanel::top("ribbon").exact_height(h + 6.0).frame(egui::Frame::new().fill(RAISED).inner_margin(Margin::symmetric(8, 3))).show(ctx, |ui| {
            ScrollArea::horizontal().id_salt("ribbon scroll").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for item in items {
                    let (glyph_, name, on) = match item {
                        Sep => { ui.add(Separator::default().vertical().spacing(10.0)); continue; }
                        Cmd(c, name) => (cmds::table().iter().find(|x| x.c == c).map_or(ph::DOT_OUTLINE, |x| x.icon), name, !matches!(c, C::Panel) && self.live(c)),
                        T(t, name) => (match t { Tool::Select => ph::CURSOR, Tool::Move => cmd_icon(C::Move), Tool::Scale => cmd_icon(C::Scale), _ => cmd_icon(C::Rotate) }, name, self.ed.tool == t),
                    };
                    let (r, s) = ui.allocate_exact_size(vec2(68.0, h), Sense::click());
                    if s.is_pointer_button_down_on() { ui.painter().rect_filled(r.shrink(2.), 6., Color32::from_rgb(44,112,184)); } else if on { ui.painter().rect_filled(r, 6.0, Color32::from_rgb(119,195,255)); } else if s.hovered() { ui.painter().rect_filled(r, 4.0, HOVER); }
                    let col = if on { Color32::BLACK } else if matches!(item, Cmd(C::Delete, _)) { RED } else { TEXT };
                    glyph(ui.painter(), r.center() - vec2(0.0, 8.0), glyph_, 21.0, if on { col } else { match name { "Delete" => RED, "Part" | "Add" => Color32::from_rgb(100,220,150), "Move" | "Scale" | "Rotate" => Color32::from_rgb(100,180,255), "Import" | "Export" => Color32::from_rgb(245,185,65), _ => Color32::from_rgb(185,155,245) } });
                    ui.painter().text(r.center() + vec2(0.0, h * 0.5 - 11.0), Align2::CENTER_CENTER, name, font(11.0), col);
                    s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
                    if s.clicked() { match item { Cmd(c, _) => *act = Some(c), T(t, _) => self.ed.tool = t, Sep => {} } }
                }
            }));
        });
    }

    fn pick_tab(&mut self, i: usize) {
        let ed = &mut self.ed;
        if i==1 { ed.leave_vfx(); ed.enter_anim(); }
        else { ed.leave_anim(); ed.leave_vfx(); ed.set_mode(if i==2 && !ed.sel.is_empty(){Mode::Edit}else{Mode::Object}); }
    }
}

fn cmd_icon(c: C) -> &'static str { cmds::table().iter().find(|x| x.c == c).map_or(ph::DOT_OUTLINE, |x| x.icon) }
