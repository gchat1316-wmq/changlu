use std::sync::atomic::{AtomicU8, Ordering};

use chrono::Timelike as _;
use gpui::{App, Global};
use image::{ImageBuffer, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::{i18n::tr, platform, store};

const STORE_SECTION: &str = "app_icon_progress";

pub const OWL_EXPORT_TARGET: u32 = 3;
pub const LENS_EXPORT_TARGET: u32 = 10;
pub const LENS_FEATURE_TARGET: usize = 3;
pub const LENS_RECORDED_SECONDS_TARGET: u64 = 1800;

const CLASSIC_DOCK_PNG: &[u8] = include_bytes!("../assets/dock-icon.png");
const OWL_DOCK_PNG: &[u8] = include_bytes!("../assets/images/app-icon-owl.png");
const LENS_DOCK_PNG: &[u8] = include_bytes!("../assets/images/app-icon-lens.png");

const OWL_TRAY_PNG: &[u8] = include_bytes!("../assets/tray/tray-icon-owl.png");
const LENS_TRAY_PNG: &[u8] = include_bytes!("../assets/tray/tray-icon-lens.png");

static ACTIVE_ICON_RAW: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppIcon {
    #[default]
    Classic,
    Owl,
    Lens,
}

impl AppIcon {
    pub const ALL: [Self; 3] = [Self::Classic, Self::Owl, Self::Lens];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Owl => "owl",
            Self::Lens => "lens",
        }
    }

    const fn as_u8(self) -> u8 {
        match self {
            Self::Classic => 0,
            Self::Owl => 1,
            Self::Lens => 2,
        }
    }

    const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Owl,
            2 => Self::Lens,
            _ => Self::Classic,
        }
    }

    pub const fn image_asset(self) -> &'static str {
        match self {
            Self::Classic => "images/app-icon.png",
            Self::Owl => "images/app-icon-owl.png",
            Self::Lens => "images/app-icon-lens.png",
        }
    }

    pub const fn dock_png(self) -> &'static [u8] {
        match self {
            Self::Classic => CLASSIC_DOCK_PNG,
            Self::Owl => OWL_DOCK_PNG,
            Self::Lens => LENS_DOCK_PNG,
        }
    }

    pub const fn tray_png(self) -> Option<&'static [u8]> {
        match self {
            Self::Classic => None,
            Self::Owl => Some(OWL_TRAY_PNG),
            Self::Lens => Some(LENS_TRAY_PNG),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Classic => tr::settings::general::app_icon::classic::title(),
            Self::Owl => tr::settings::general::app_icon::owl::title(),
            Self::Lens => tr::settings::general::app_icon::lens::title(),
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Classic => tr::settings::general::app_icon::classic::subtitle(),
            Self::Owl => tr::settings::general::app_icon::owl::subtitle(),
            Self::Lens => tr::settings::general::app_icon::lens::subtitle(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CreatorFeature {
    Captions,
    Assistant,
    Teleprompter,
    Cover,
    TitleCard,
    Voiceover,
}

impl CreatorFeature {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Captions => "captions",
            Self::Assistant => "assistant",
            Self::Teleprompter => "teleprompter",
            Self::Cover => "cover",
            Self::TitleCard => "title_card",
            Self::Voiceover => "voiceover",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockReason {
    Exports,
    SharedCard,
    NightOwl,
    DirectorMilestones,
    EasterEgg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnlockAnnouncement {
    pub icon: AppIcon,
    pub reason: UnlockReason,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppIconProgress {
    pub selected: AppIcon,
    pub export_count: u32,
    pub recorded_seconds: u64,
    pub features_used: Vec<String>,
    pub shared_card: bool,
    pub night_owl_unlocked: bool,
    pub easter_egg_unlocked: bool,
    pub scanned_library: bool,
    pub notified_unlocks: Vec<String>,
}

impl AppIconProgress {
    pub fn is_unlocked(&self, icon: AppIcon) -> bool {
        match icon {
            AppIcon::Classic => true,
            AppIcon::Owl => {
                self.easter_egg_unlocked
                    || self.night_owl_unlocked
                    || self.shared_card
                    || self.export_count >= OWL_EXPORT_TARGET
            }
            AppIcon::Lens => {
                self.easter_egg_unlocked
                    || (self.export_count >= LENS_EXPORT_TARGET
                        && self.features_used.len() >= LENS_FEATURE_TARGET
                        && self.recorded_seconds >= LENS_RECORDED_SECONDS_TARGET)
            }
        }
    }

    pub fn effective_selected(&self) -> AppIcon {
        if self.is_unlocked(self.selected) {
            self.selected
        } else {
            AppIcon::Classic
        }
    }

    pub fn recorded_minutes(&self) -> u64 {
        self.recorded_seconds / 60
    }

    pub fn feature_count(&self) -> usize {
        self.features_used.len()
    }

    pub fn record_feature(&mut self, feature: CreatorFeature) -> bool {
        let key = feature.key();
        if self.features_used.iter().any(|existing| existing == key) {
            return false;
        }
        self.features_used.push(key.to_string());
        true
    }

    pub fn apply_export_at(&mut self, hour: u32) -> Vec<UnlockAnnouncement> {
        let owl_before = self.is_unlocked(AppIcon::Owl);
        let lens_before = self.is_unlocked(AppIcon::Lens);
        self.export_count = self.export_count.saturating_add(1);
        let night_triggered = is_night_owl_hour(hour) && !self.night_owl_unlocked;
        if night_triggered {
            self.night_owl_unlocked = true;
        }
        let mut newly = Vec::new();
        if !owl_before && self.is_unlocked(AppIcon::Owl) {
            let reason = if night_triggered {
                UnlockReason::NightOwl
            } else {
                UnlockReason::Exports
            };
            if self.mark_notified(AppIcon::Owl) {
                newly.push(UnlockAnnouncement {
                    icon: AppIcon::Owl,
                    reason,
                });
            }
        }
        if !lens_before && self.is_unlocked(AppIcon::Lens) && self.mark_notified(AppIcon::Lens) {
            newly.push(UnlockAnnouncement {
                icon: AppIcon::Lens,
                reason: UnlockReason::DirectorMilestones,
            });
        }
        newly
    }

    pub fn apply_recording_at(&mut self, duration_secs: u64, hour: u32) -> Vec<UnlockAnnouncement> {
        let owl_before = self.is_unlocked(AppIcon::Owl);
        let lens_before = self.is_unlocked(AppIcon::Lens);
        self.recorded_seconds = self.recorded_seconds.saturating_add(duration_secs);
        if is_night_owl_hour(hour) {
            self.night_owl_unlocked = true;
        }
        let mut newly = Vec::new();
        if !owl_before && self.is_unlocked(AppIcon::Owl) && self.mark_notified(AppIcon::Owl) {
            newly.push(UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::NightOwl,
            });
        }
        if !lens_before && self.is_unlocked(AppIcon::Lens) && self.mark_notified(AppIcon::Lens) {
            newly.push(UnlockAnnouncement {
                icon: AppIcon::Lens,
                reason: UnlockReason::DirectorMilestones,
            });
        }
        newly
    }

    pub fn apply_feature(&mut self, feature: CreatorFeature) -> Option<UnlockAnnouncement> {
        let lens_before = self.is_unlocked(AppIcon::Lens);
        if !self.record_feature(feature) {
            return None;
        }
        if !lens_before && self.is_unlocked(AppIcon::Lens) && self.mark_notified(AppIcon::Lens) {
            return Some(UnlockAnnouncement {
                icon: AppIcon::Lens,
                reason: UnlockReason::DirectorMilestones,
            });
        }
        None
    }

    pub fn apply_share_card(&mut self) -> Option<UnlockAnnouncement> {
        let owl_before = self.is_unlocked(AppIcon::Owl);
        self.shared_card = true;
        if !owl_before && self.is_unlocked(AppIcon::Owl) && self.mark_notified(AppIcon::Owl) {
            return Some(UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::SharedCard,
            });
        }
        None
    }

    pub fn apply_easter_egg(&mut self) -> Vec<UnlockAnnouncement> {
        let owl_before = self.is_unlocked(AppIcon::Owl);
        let lens_before = self.is_unlocked(AppIcon::Lens);
        self.easter_egg_unlocked = true;
        let mut newly = Vec::new();
        if !owl_before && self.mark_notified(AppIcon::Owl) {
            newly.push(UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::EasterEgg,
            });
        }
        if !lens_before && self.mark_notified(AppIcon::Lens) {
            newly.push(UnlockAnnouncement {
                icon: AppIcon::Lens,
                reason: UnlockReason::EasterEgg,
            });
        }
        newly
    }

    pub fn apply_library_seed(&mut self, project_count: u32, total_recorded_secs: u64) -> bool {
        if self.scanned_library {
            return false;
        }
        self.scanned_library = true;
        let seeded_exports = project_count.min(LENS_EXPORT_TARGET);
        if seeded_exports > self.export_count {
            self.export_count = seeded_exports;
        }
        if total_recorded_secs > self.recorded_seconds {
            self.recorded_seconds = total_recorded_secs;
        }
        if self.is_unlocked(AppIcon::Owl) {
            self.mark_notified(AppIcon::Owl);
        }
        if self.is_unlocked(AppIcon::Lens) {
            self.mark_notified(AppIcon::Lens);
        }
        true
    }

    fn mark_notified(&mut self, icon: AppIcon) -> bool {
        let id = icon.id();
        if self.notified_unlocks.iter().any(|existing| existing == id) {
            return false;
        }
        self.notified_unlocks.push(id.to_string());
        true
    }

    fn load() -> Self {
        let section = store::store_section(STORE_SECTION);
        if section.is_empty() {
            return Self::default();
        }
        serde_json::from_value(serde_json::Value::Object(section)).unwrap_or_default()
    }

    fn save(&self) {
        if let Ok(value) = serde_json::to_value(self) {
            store::set_store_value(STORE_SECTION, value);
        }
    }
}

pub fn is_night_owl_hour(hour: u32) -> bool {
    hour >= 23 || hour < 5
}

fn current_local_hour() -> u32 {
    chrono::Local::now().hour()
}

struct AppIconState {
    progress: AppIconProgress,
    pending_announcement: Option<UnlockAnnouncement>,
}

impl Global for AppIconState {}

pub fn active_icon_atomic() -> AppIcon {
    AppIcon::from_u8(ACTIVE_ICON_RAW.load(Ordering::Relaxed))
}

pub fn active_tray_png_atomic() -> Option<&'static [u8]> {
    active_icon_atomic().tray_png()
}

pub fn init(cx: &mut App) {
    let progress = AppIconProgress::load();
    let active = progress.effective_selected();
    let needs_seed = !progress.scanned_library;
    ACTIVE_ICON_RAW.store(active.as_u8(), Ordering::Relaxed);
    cx.set_global(AppIconState {
        progress,
        pending_announcement: None,
    });
    apply_system_dock_icon(active);

    if needs_seed {
        cx.spawn(async move |cx| {
            let (count, secs) = cx
                .background_executor()
                .spawn(async move { scan_existing_library_stats() })
                .await;
            let _ = cx.update(|cx| {
                if !cx.has_global::<AppIconState>() {
                    return;
                }
                let state = cx.global_mut::<AppIconState>();
                if state.progress.apply_library_seed(count, secs) {
                    state.progress.save();
                    cx.refresh_windows();
                }
            });
        })
        .detach();
    }
}

pub fn snapshot(cx: &App) -> AppIconProgress {
    cx.try_global::<AppIconState>()
        .map(|state| state.progress.clone())
        .unwrap_or_default()
}

pub fn active_icon(cx: &App) -> AppIcon {
    cx.try_global::<AppIconState>()
        .map(|state| state.progress.effective_selected())
        .unwrap_or(AppIcon::Classic)
}

pub fn active_image_asset(cx: &App) -> &'static str {
    active_icon(cx).image_asset()
}

pub fn pending_announcement(cx: &App) -> Option<UnlockAnnouncement> {
    cx.try_global::<AppIconState>()
        .and_then(|state| state.pending_announcement)
}

pub fn dismiss_announcement(cx: &mut App) {
    if cx.has_global::<AppIconState>() {
        cx.global_mut::<AppIconState>().pending_announcement = None;
        cx.refresh_windows();
    }
}

pub fn select(icon: AppIcon, cx: &mut App) -> bool {
    if !cx.has_global::<AppIconState>() {
        return false;
    }
    let changed = {
        let state = cx.global_mut::<AppIconState>();
        if !state.progress.is_unlocked(icon) {
            return false;
        }
        let changed = state.progress.selected != icon;
        state.progress.selected = icon;
        if state
            .pending_announcement
            .is_some_and(|announcement| announcement.icon == icon)
        {
            state.pending_announcement = None;
        }
        state.progress.save();
        changed
    };
    ACTIVE_ICON_RAW.store(icon.as_u8(), Ordering::Relaxed);
    apply_system_dock_icon(icon);
    crate::tray::refresh_icon(cx);
    if changed {
        cx.refresh_windows();
    }
    true
}

pub fn record_export(cx: &mut App) {
    if !cx.has_global::<AppIconState>() {
        return;
    }
    let hour = current_local_hour();
    let announced = {
        let state = cx.global_mut::<AppIconState>();
        let newly = state.progress.apply_export_at(hour);
        state.progress.save();
        if let Some(&first) = newly.first() {
            state.pending_announcement = Some(first);
            Some(first)
        } else {
            None
        }
    };
    if announced.is_some() {
        cx.refresh_windows();
    }
}

pub fn record_recording_finished(duration_secs: u64, cx: &mut App) {
    if duration_secs < 3 || !cx.has_global::<AppIconState>() {
        return;
    }
    let hour = current_local_hour();
    let announced = {
        let state = cx.global_mut::<AppIconState>();
        let newly = state.progress.apply_recording_at(duration_secs, hour);
        state.progress.save();
        if let Some(&first) = newly.first() {
            state.pending_announcement = Some(first);
            Some(first)
        } else {
            None
        }
    };
    if announced.is_some() {
        cx.refresh_windows();
    }
}

pub fn record_feature(feature: CreatorFeature, cx: &mut App) {
    if !cx.has_global::<AppIconState>() {
        return;
    }
    let announced = {
        let state = cx.global_mut::<AppIconState>();
        let newly = state.progress.apply_feature(feature);
        state.progress.save();
        if let Some(first) = newly {
            state.pending_announcement = Some(first);
            Some(first)
        } else {
            None
        }
    };
    if announced.is_some() {
        cx.refresh_windows();
    }
}

pub fn unlock_all_easter_egg(cx: &mut App) -> bool {
    if !cx.has_global::<AppIconState>() {
        return false;
    }
    let newly_unlocked = {
        let state = cx.global_mut::<AppIconState>();
        let newly = state.progress.apply_easter_egg();
        state.progress.save();
        if let Some(&first) = newly.first() {
            state.pending_announcement = Some(first);
            true
        } else {
            false
        }
    };
    cx.refresh_windows();
    newly_unlocked
}

pub struct ShareCardOutcome {
    pub newly_unlocked_owl: bool,
}

pub fn generate_and_copy_share_card(cx: &mut App) -> Result<ShareCardOutcome, String> {
    let progress = snapshot(cx);
    let png_bytes = render_share_card_png(&progress)?;
    let clipboard_image = platform::prepare_clipboard_image(png_bytes)?;
    platform::write_clipboard_image(clipboard_image, cx)?;

    let newly_unlocked_owl = if cx.has_global::<AppIconState>() {
        let state = cx.global_mut::<AppIconState>();
        let newly = state.progress.apply_share_card();
        state.progress.save();
        if let Some(first) = newly {
            state.pending_announcement = Some(first);
            true
        } else {
            false
        }
    } else {
        false
    };
    cx.refresh_windows();
    Ok(ShareCardOutcome { newly_unlocked_owl })
}

fn apply_system_dock_icon(icon: AppIcon) {
    let bundled = std::env::current_exe()
        .is_ok_and(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"));
    match icon {
        AppIcon::Classic if bundled => platform::reset_bundle_dock_icon(),
        AppIcon::Classic => platform::set_dock_icon(CLASSIC_DOCK_PNG),
        AppIcon::Owl | AppIcon::Lens => platform::set_custom_dock_icon(icon.dock_png()),
    }
}

fn scan_existing_library_stats() -> (u32, u64) {
    let items = crate::library::list_recordings();
    let count = items.len().min(u32::MAX as usize) as u32;
    let mut total_secs = 0.0_f64;
    for item in items {
        if let Some(secs) = item
            .duration_secs
            .filter(|secs| secs.is_finite() && *secs > 0.0)
        {
            total_secs += secs;
        }
    }
    (count, total_secs.round() as u64)
}

fn render_share_card_png(progress: &AppIconProgress) -> Result<Vec<u8>, String> {
    const W: u32 = 960;
    const H: u32 = 540;
    let mut canvas: RgbaImage = ImageBuffer::new(W, H);

    for (x, y, pixel) in canvas.enumerate_pixels_mut() {
        let fx = x as f32 / W as f32;
        let fy = y as f32 / H as f32;
        let dx = fx - 0.18;
        let dy = fy - 0.18;
        let glow_a = (-(dx * dx + dy * dy) * 5.2).exp();
        let dx2 = fx - 0.84;
        let dy2 = fy - 0.78;
        let glow_b = (-(dx2 * dx2 + dy2 * dy2) * 4.5).exp();

        let r = (14.0 + 18.0 * fy + 44.0 * glow_a + 14.0 * glow_b).clamp(0.0, 255.0) as u8;
        let g = (15.0 + 18.0 * fy + 18.0 * glow_a + 32.0 * glow_b).clamp(0.0, 255.0) as u8;
        let b = (20.0 + 24.0 * fy + 24.0 * glow_a + 62.0 * glow_b).clamp(0.0, 255.0) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }

    draw_rounded_card(
        &mut canvas,
        CardRect {
            x: 56,
            y: 56,
            w: W - 112,
            h: H - 112,
            radius: 36,
        },
        Rgba([28, 30, 38, 224]),
        Rgba([255, 255, 255, 34]),
    );

    if let Ok(icon_img) = image::load_from_memory(CLASSIC_DOCK_PNG) {
        let resized = icon_img
            .resize_exact(196, 196, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        image::imageops::overlay(&mut canvas, &resized, 108, 172);
    }

    if let Ok(owl_img) = image::load_from_memory(OWL_DOCK_PNG) {
        let resized = owl_img
            .resize_exact(92, 92, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        image::imageops::overlay(&mut canvas, &resized, 360, 128);
    }

    if let Ok(lens_img) = image::load_from_memory(LENS_DOCK_PNG) {
        let resized = lens_img
            .resize_exact(92, 92, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        image::imageops::overlay(&mut canvas, &resized, 472, 128);
    }

    let bars = [
        (
            progress.export_count.min(LENS_EXPORT_TARGET) as f32 / LENS_EXPORT_TARGET as f32,
            Rgba([239, 68, 68, 240]),
        ),
        (
            progress.feature_count().min(LENS_FEATURE_TARGET) as f32 / LENS_FEATURE_TARGET as f32,
            Rgba([96, 165, 250, 240]),
        ),
        (
            progress.recorded_seconds.min(LENS_RECORDED_SECONDS_TARGET) as f32
                / LENS_RECORDED_SECONDS_TARGET as f32,
            Rgba([167, 139, 250, 240]),
        ),
    ];

    for (idx, (ratio, fill)) in bars.iter().enumerate() {
        let bx = 360;
        let by = 264 + (idx as u32) * 52;
        let bw = 480;
        let bh = 22;
        draw_rounded_card(
            &mut canvas,
            CardRect {
                x: bx,
                y: by,
                w: bw,
                h: bh,
                radius: 11,
            },
            Rgba([255, 255, 255, 24]),
            Rgba([255, 255, 255, 20]),
        );
        let fill_w = ((bw as f32) * ratio.clamp(0.14, 1.0)).round() as u32;
        draw_rounded_card(
            &mut canvas,
            CardRect {
                x: bx,
                y: by,
                w: fill_w,
                h: bh,
                radius: 11,
            },
            *fill,
            *fill,
        );
    }

    let mut out = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut out);
    image::ImageEncoder::write_image(
        encoder,
        canvas.as_raw(),
        W,
        H,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|error| format!("Failed to encode share card: {error}"))?;
    Ok(out)
}

#[derive(Clone, Copy)]
struct CardRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    radius: u32,
}

fn draw_rounded_card(canvas: &mut RgbaImage, rect: CardRect, fill: Rgba<u8>, border: Rgba<u8>) {
    let x0 = rect.x;
    let y0 = rect.y;
    let w = rect.w;
    let h = rect.h;
    let r = rect.radius.min(w / 2).min(h / 2) as f32;
    let x1 = x0.saturating_add(w).min(canvas.width());
    let y1 = y0.saturating_add(h).min(canvas.height());

    for y in y0..y1 {
        for x in x0..x1 {
            let lx = (x - x0) as f32;
            let ly = (y - y0) as f32;
            let rx = (w as f32 - 1.0) - lx;
            let ry = (h as f32 - 1.0) - ly;

            let dx = (r - lx).max(0.0).max(r - rx);
            let dy = (r - ly).max(0.0).max(r - ry);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > r {
                continue;
            }
            let is_border =
                (dist >= r - 1.5 && r > 0.0) || lx < 1.0 || ly < 1.0 || rx < 1.0 || ry < 1.0;
            let src = if is_border { border } else { fill };
            let dst = canvas.get_pixel_mut(x, y);
            *dst = blend_rgba(*dst, src);
        }
    }
}

fn blend_rgba(dst: Rgba<u8>, src: Rgba<u8>) -> Rgba<u8> {
    let sa = src[3] as f32 / 255.0;
    let inv = 1.0 - sa;
    Rgba([
        (src[0] as f32 * sa + dst[0] as f32 * inv).round() as u8,
        (src[1] as f32 * sa + dst[1] as f32 * inv).round() as u8,
        (src[2] as f32 * sa + dst[2] as f32 * inv).round() as u8,
        255,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_is_always_unlocked_and_others_start_locked() {
        let progress = AppIconProgress::default();
        assert!(progress.is_unlocked(AppIcon::Classic));
        assert!(!progress.is_unlocked(AppIcon::Owl));
        assert!(!progress.is_unlocked(AppIcon::Lens));
        assert_eq!(progress.effective_selected(), AppIcon::Classic);
    }

    #[test]
    fn owl_unlocks_after_three_exports_during_daytime() {
        let mut progress = AppIconProgress::default();
        assert!(progress.apply_export_at(14).is_empty());
        assert!(progress.apply_export_at(15).is_empty());
        assert!(!progress.is_unlocked(AppIcon::Owl));

        let unlocked = progress.apply_export_at(16);
        assert_eq!(
            unlocked,
            vec![UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::Exports,
            }]
        );
        assert!(progress.is_unlocked(AppIcon::Owl));
        assert!(progress.apply_export_at(17).is_empty());
    }

    #[test]
    fn owl_unlocks_immediately_via_night_owl_window() {
        assert!(is_night_owl_hour(23));
        assert!(is_night_owl_hour(0));
        assert!(is_night_owl_hour(4));
        assert!(!is_night_owl_hour(5));
        assert!(!is_night_owl_hour(22));

        let mut progress = AppIconProgress::default();
        let unlocked = progress.apply_recording_at(45, 2);
        assert_eq!(
            unlocked,
            vec![UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::NightOwl,
            }]
        );
        assert!(progress.is_unlocked(AppIcon::Owl));
    }

    #[test]
    fn owl_unlocks_immediately_via_share_card() {
        let mut progress = AppIconProgress::default();
        let unlocked = progress.apply_share_card();
        assert_eq!(
            unlocked,
            Some(UnlockAnnouncement {
                icon: AppIcon::Owl,
                reason: UnlockReason::SharedCard,
            })
        );
        assert!(progress.is_unlocked(AppIcon::Owl));
        assert!(progress.apply_share_card().is_none());
    }

    #[test]
    fn lens_requires_all_three_creator_milestones() {
        let mut progress = AppIconProgress {
            export_count: 10,
            recorded_seconds: 1799,
            features_used: vec!["captions".into(), "cover".into(), "assistant".into()],
            ..Default::default()
        };
        assert!(!progress.is_unlocked(AppIcon::Lens));

        let unlocked = progress.apply_recording_at(1, 12);
        assert!(unlocked.contains(&UnlockAnnouncement {
            icon: AppIcon::Lens,
            reason: UnlockReason::DirectorMilestones,
        }));
        assert!(progress.is_unlocked(AppIcon::Lens));
    }

    #[test]
    fn easter_egg_unlocks_both_hidden_icons_once() {
        let mut progress = AppIconProgress::default();
        let unlocked = progress.apply_easter_egg();
        assert_eq!(unlocked.len(), 2);
        assert!(progress.is_unlocked(AppIcon::Owl));
        assert!(progress.is_unlocked(AppIcon::Lens));
        assert!(progress.apply_easter_egg().is_empty());
    }

    #[test]
    fn share_card_renders_valid_png() {
        let png = render_share_card_png(&AppIconProgress::default()).expect("png");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
