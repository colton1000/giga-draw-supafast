#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::fs::File;
use std::io::Write;
use std::mem::size_of;
use std::ptr::{null, null_mut};

type Hwnd = *mut c_void;
type Hdc = *mut c_void;
type Hinstance = *mut c_void;
type Hbrush = *mut c_void;
type Hpen = *mut c_void;
type Hcursor = *mut c_void;
type Hicon = *mut c_void;
type Hmenu = *mut c_void;
type Handle = *mut c_void;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_KEYDOWN: u32 = 0x0100;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_NCCREATE: u32 = 0x0081;
const WM_GETMINMAXINFO: u32 = 0x0024;
const GWLP_USERDATA: i32 = -21;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const CW_USEDEFAULT: i32 = 0x80000000u32 as i32;
const IDC_ARROW: usize = 32512;
const PS_SOLID: i32 = 0;
const PS_DOT: i32 = 2;
const TRANSPARENT: i32 = 1;
const DEFAULT_GUI_FONT: i32 = 17;
const VK_CONTROL: i32 = 0x11;
const VK_DELETE: usize = 0x2E;
const VK_Z: usize = 0x5A;
const VK_S: usize = 0x53;
const OFN_OVERWRITEPROMPT: u32 = 0x00000002;
const OFN_PATHMUSTEXIST: u32 = 0x00000800;
const SRCCOPY: u32 = 0x00CC0020;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: i32,
    paint: WinRect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
    time: u32,
    point: Point,
    private: u32,
}

type WindowProc = unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult;

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: Option<WindowProc>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: Hinstance,
    icon: Hicon,
    cursor: Hcursor,
    background: Hbrush,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct CreateStructW {
    create_params: *mut c_void,
    instance: Hinstance,
    menu: Hmenu,
    parent: Hwnd,
    cy: i32,
    cx: i32,
    y: i32,
    x: i32,
    style: i32,
    name: *const u16,
    class: *const u16,
    ex_style: u32,
}

#[repr(C)]
struct MinMaxInfo {
    reserved: Point,
    max_size: Point,
    max_position: Point,
    min_track_size: Point,
    max_track_size: Point,
}

#[repr(C)]
struct OpenFileNameW {
    struct_size: u32,
    owner: Hwnd,
    instance: Hinstance,
    filter: *const u16,
    custom_filter: *mut u16,
    max_custom_filter: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_file_title: u32,
    initial_dir: *const u16,
    title: *const u16,
    flags: u32,
    file_offset: u16,
    file_extension: u16,
    default_extension: *const u16,
    custom_data: Lparam,
    hook: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> u32>,
    template_name: *const u16,
    reserved: *mut c_void,
    reserved_word: u32,
    flags_ex: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(ex_style: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, width: i32, height: i32, parent: Hwnd, menu: Hmenu,
        instance: Hinstance, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut WinRect) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const WinRect, erase: i32) -> i32;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn LoadCursorW(instance: Hinstance, name: *const u16) -> Hcursor;
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn SetCapture(hwnd: Hwnd) -> Hwnd;
    fn GetCapture() -> Hwnd;
    fn ReleaseCapture() -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn FillRect(dc: Hdc, rect: *const WinRect, brush: Hbrush) -> i32;
    fn FrameRect(dc: Hdc, rect: *const WinRect, brush: Hbrush) -> i32;
    fn SetTextColor(dc: Hdc, color: u32) -> u32;
    fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    fn TextOutW(dc: Hdc, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    fn SelectObject(dc: Hdc, object: Handle) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn CreatePen(style: i32, width: i32, color: u32) -> Hpen;
    fn MoveToEx(dc: Hdc, x: i32, y: i32, old: *mut Point) -> i32;
    fn LineTo(dc: Hdc, x: i32, y: i32) -> i32;
    fn Ellipse(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn RoundRect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32, ew: i32, eh: i32) -> i32;
    fn SaveDC(dc: Hdc) -> i32;
    fn RestoreDC(dc: Hdc, saved: i32) -> i32;
    fn IntersectClipRect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn GetStockObject(index: i32) -> Handle;
    fn CreateCompatibleDC(dc: Hdc) -> Hdc;
    fn CreateCompatibleBitmap(dc: Hdc, width: i32, height: i32) -> Handle;
    fn BitBlt(dest: Hdc, x: i32, y: i32, width: i32, height: i32, src: Hdc, sx: i32, sy: i32, rop: u32) -> i32;
    fn DeleteDC(dc: Hdc) -> i32;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
}

const PALETTE: [u32; 24] = [
    0x002C32E8, 0x002B70F5, 0x001EA2FF, 0x0000C8F2, 0x0000B99A, 0x0039A74A,
    0x006AC328, 0x0000D78A, 0x00009AD2, 0x00D08835, 0x00A850DD, 0x00F04A91,
    0x00C83D75, 0x008C64D2, 0x00504AC9, 0x00434136, 0x006C6A63, 0x0096938C,
    0x00B3B0A9, 0x00D2CFC8, 0x00F5F2EC, 0x00FFFFFF, 0x002B2521, 0x00000000,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pencil,
    Pen,
    Brush,
    Eraser,
}

impl Tool {
    fn name(self) -> &'static str {
        match self {
            Self::Pencil => "Pencil",
            Self::Pen => "Pen",
            Self::Brush => "Paint brush",
            Self::Eraser => "Eraser",
        }
    }
}

#[derive(Clone)]
struct Stroke {
    points: Vec<Point>,
    color: u32,
    tool: Tool,
    size: i32,
    smooth: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Theme { Light, Night, Candy }

#[derive(Clone, Copy)]
struct ThemeColors {
    background: u32, toolbar: u32, divider: u32, heading: u32, muted: u32,
    button: u32, button_edge: u32, text: u32, selected: u32, selected_edge: u32,
    selected_text: u32, accent: u32, accent_text: u32, shadow: u32,
    canvas_edge: u32, footer: u32,
}

impl Theme {
    fn colors(self) -> ThemeColors {
        match self {
            Self::Light => ThemeColors {
                background: 0x00F6F7FA, toolbar: 0x00FFFFFF, divider: 0x00E8E7E3,
                heading: 0x00273F55, muted: 0x00858D97, button: 0x00FFFFFF,
                button_edge: 0x00D9D8D3, text: 0x003D444E, selected: 0x00EAE4FF,
                selected_edge: 0x00C55219, selected_text: 0x00A54718,
                accent: 0x00E85B27, accent_text: 0x00FFFFFF,
                shadow: 0x00E4E5E8, canvas_edge: 0x00E1E2E5, footer: 0x00656D78,
            },
            Self::Night => ThemeColors {
                background: 0x0023211C, toolbar: 0x00302D27, divider: 0x00403B34,
                heading: 0x00E8D6B5, muted: 0x00B4AA9A, button: 0x003A362F,
                button_edge: 0x00574F45, text: 0x00F2E9DB, selected: 0x00544934,
                selected_edge: 0x00C1A958, selected_text: 0x00F7E5B7,
                accent: 0x00D9A442, accent_text: 0x00272118,
                shadow: 0x001A1917, canvas_edge: 0x00574F45, footer: 0x00C7BCA9,
            },
            Self::Candy => ThemeColors {
                background: 0x00F9F1F9, toolbar: 0x00FFF8FF, divider: 0x00EAD8E8,
                heading: 0x00794D77, muted: 0x00A17D99, button: 0x00FFF9FF,
                button_edge: 0x00E3CAE4, text: 0x00674663, selected: 0x00F5D9F1,
                selected_edge: 0x00C26AA7, selected_text: 0x00874470,
                accent: 0x00B95EA9, accent_text: 0x00FFFFFF,
                shadow: 0x00E5D6E4, canvas_edge: 0x00E0D5E0, footer: 0x00876A84,
            },
        }
    }

    fn name(self) -> &'static str {
        match self { Self::Light => "Light", Self::Night => "Night", Self::Candy => "Candy" }
    }
}

#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Rect {
    fn contains(self, p: Point) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }

    fn win(self) -> WinRect {
        WinRect { left: self.left, top: self.top, right: self.right, bottom: self.bottom }
    }
}

struct Layout {
    canvas: Rect,
    tools: [Rect; 4],
    smooth: Rect,
    slider: Rect,
    themes: [Rect; 3],
    colors: [Rect; 24],
    undo: Rect,
    save: Rect,
    clear: Rect,
}

impl Layout {
    fn new(width: i32, height: i32) -> Self {
        let tool_x = 210;
        let tools = std::array::from_fn(|i| {
            let x = tool_x + i as i32 * 72;
            Rect { left: x, top: 17, right: x + 68, bottom: 53 }
        });
        let colors = std::array::from_fn(|i| {
            let x = 24 + i as i32 * 35;
            Rect { left: x, top: 130, right: x + 27, bottom: 155 }
        });
        Self {
            canvas: Rect { left: 22, top: 178, right: width - 22, bottom: height - 42 },
            tools,
            smooth: Rect { left: 502, top: 17, right: 604, bottom: 53 },
            slider: Rect { left: 112, top: 76, right: (width - 400).max(252), bottom: 116 },
            themes: std::array::from_fn(|i| {
                let x = width - 255 + i as i32 * 76;
                Rect { left: x, top: 78, right: x + 68, bottom: 112 }
            }),
            colors,
            undo: Rect { left: width - 286, top: 17, right: width - 200, bottom: 53 },
            save: Rect { left: width - 190, top: 17, right: width - 108, bottom: 53 },
            clear: Rect { left: width - 98, top: 17, right: width - 22, bottom: 53 },
        }
    }
}

struct App {
    strokes: Vec<Stroke>,
    active: Option<Stroke>,
    tool: Tool,
    color: u32,
    size: i32,
    size_index: usize,
    smooth: bool,
    dragging_slider: bool,
    theme: Theme,
    status: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            strokes: Vec::new(),
            active: None,
            tool: Tool::Brush,
            color: PALETTE[0],
            size: 18,
            size_index: 1,
            smooth: true,
            dragging_slider: false,
            theme: Theme::Light,
            status: "Drag on the canvas to draw  ·  Ctrl+Z undo  ·  Ctrl+S save".to_owned(),
        }
    }
}

impl App {
    fn make_stroke(&self, at: Point) -> Stroke {
        Stroke { points: vec![at], color: self.color, tool: self.tool, size: self.size, smooth: self.smooth }
    }

    fn undo(&mut self) {
        if self.strokes.pop().is_some() {
            self.status = "Last stroke undone.".to_owned();
        } else {
            self.status = "There is nothing to undo yet.".to_owned();
        }
    }

    fn save(&mut self, hwnd: Hwnd, layout: &Layout) {
        let mut path = [0u16; 32_768];
        let filter: Vec<u16> = "Bitmap image (*.bmp)\0*.bmp\0All files\0*.*\0\0".encode_utf16().collect();
        let def_ext: Vec<u16> = "bmp\0".encode_utf16().collect();
        let mut ofn = OpenFileNameW {
            struct_size: size_of::<OpenFileNameW>() as u32,
            owner: hwnd,
            instance: null_mut(),
            filter: filter.as_ptr(),
            custom_filter: null_mut(),
            max_custom_filter: 0,
            filter_index: 1,
            file: path.as_mut_ptr(),
            max_file: path.len() as u32,
            file_title: null_mut(),
            max_file_title: 0,
            initial_dir: null(),
            title: wide_null("Save your drawing"),
            flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST,
            file_offset: 0,
            file_extension: 0,
            default_extension: def_ext.as_ptr(),
            custom_data: 0,
            hook: None,
            template_name: null(),
            reserved: null_mut(),
            reserved_word: 0,
            flags_ex: 0,
        };
        let chosen = unsafe { GetSaveFileNameW(&mut ofn) };
        if chosen == 0 { return; }
        let len = path.iter().position(|c| *c == 0).unwrap_or(path.len());
        let path = String::from_utf16_lossy(&path[..len]);
        match write_bmp(&path, layout, &self.strokes) {
            Ok(()) => self.status = format!("Saved your drawing to {path}"),
            Err(err) => self.status = format!("Could not save drawing: {err}"),
        }
    }
}

fn wide_null(s: &str) -> *const u16 {
    // Static strings passed to Win32 APIs must end in a UTF-16 NUL.
    let mut value: Vec<u16> = s.encode_utf16().collect();
    value.push(0);
    Box::leak(value.into_boxed_slice()).as_ptr()
}

fn lighten(color: u32) -> u32 {
    let blend = |c: u32| ((c & 255) + 255) / 2;
    blend(color & 255) | (blend((color >> 8) & 255) << 8) | (blend((color >> 16) & 255) << 16)
}

unsafe fn fill(dc: Hdc, rect: Rect, color: u32) {
    let brush = unsafe { CreateSolidBrush(color) };
    unsafe { FillRect(dc, &rect.win(), brush); DeleteObject(brush); }
}

unsafe fn text(dc: Hdc, x: i32, y: i32, value: &str, color: u32) {
    let wide: Vec<u16> = value.encode_utf16().collect();
    unsafe { SetTextColor(dc, color); TextOutW(dc, x, y, wide.as_ptr(), wide.len() as i32); }
}

unsafe fn button(dc: Hdc, rect: Rect, label: &str, selected: bool, accent: bool, theme: ThemeColors) {
    let fill_color = if selected { theme.selected } else if accent { theme.accent } else { theme.button };
    let edge_color = if selected { theme.selected_edge } else if accent { theme.accent } else { theme.button_edge };
    let fill_brush = unsafe { CreateSolidBrush(fill_color) };
    let edge_pen = unsafe { CreatePen(PS_SOLID, 1, edge_color) };
    let old_brush = unsafe { SelectObject(dc, fill_brush) };
    let old_pen = unsafe { SelectObject(dc, edge_pen) };
    unsafe { RoundRect(dc, rect.left, rect.top, rect.right, rect.bottom, 9, 9); }
    unsafe { SelectObject(dc, old_brush); SelectObject(dc, old_pen); DeleteObject(fill_brush); DeleteObject(edge_pen); }
    let color = if accent { theme.accent_text } else if selected { theme.selected_text } else { theme.text };
    let tx = rect.left + if label.len() <= 2 { 12 } else { 10 };
    unsafe { text(dc, tx, rect.top + 10, label, color); }
}

fn slider_x(layout: &Layout, size: i32) -> i32 {
    let start = layout.slider.left + 10;
    let end = layout.slider.right - 10;
    start + (size.clamp(2, 48) - 2) * (end - start) / 46
}

fn slider_value(layout: &Layout, x: i32) -> i32 {
    let start = layout.slider.left + 10;
    let end = layout.slider.right - 10;
    2 + (x.clamp(start, end) - start) * 46 / (end - start).max(1)
}

fn stroke_width(tool: Tool, size: i32) -> i32 {
    match tool {
        Tool::Pencil => (size / 8).max(1),
        Tool::Pen => (size / 4).max(2),
        Tool::Brush => size.max(2),
        Tool::Eraser => size * 2,
    }
}

fn stroke_points(points: &[Point], smooth: bool) -> Vec<Point> {
    if !smooth || points.len() < 3 { return points.to_vec(); }
    let mut result = Vec::with_capacity(points.len() * 4);
    result.push(points[0]);
    for i in 0..points.len() - 1 {
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(points.len() - 1)];
        for step in 1..=4 {
            let t = step as f64 / 4.0;
            let t2 = t * t;
            let t3 = t2 * t;
            let curve = |a: i32, b: i32, c: i32, d: i32| {
                0.5 * (2.0 * b as f64 + (-a as f64 + c as f64) * t
                    + (2.0 * a as f64 - 5.0 * b as f64 + 4.0 * c as f64 - d as f64) * t2
                    + (-a as f64 + 3.0 * b as f64 - 3.0 * c as f64 + d as f64) * t3)
            };
            let point = Point { x: curve(p0.x, p1.x, p2.x, p3.x).round() as i32,
                                y: curve(p0.y, p1.y, p2.y, p3.y).round() as i32 };
            if result.last().is_none_or(|last| last.x != point.x || last.y != point.y) {
                result.push(point);
            }
        }
    }
    result
}

unsafe fn draw_stroke(dc: Hdc, stroke: &Stroke) {
    if stroke.points.is_empty() { return; }
    let points = stroke_points(&stroke.points, stroke.smooth);
    let width = stroke_width(stroke.tool, stroke.size);
    let color = if stroke.tool == Tool::Eraser { 0x00FFFFFF } else { stroke.color };
    let style = if stroke.tool == Tool::Pencil { PS_DOT } else { PS_SOLID };
    let pen = unsafe { CreatePen(style, width, color) };
    let brush = unsafe { CreateSolidBrush(color) };
    let old_pen = unsafe { SelectObject(dc, pen) };
    let old_brush = unsafe { SelectObject(dc, brush) };
    if points.len() == 1 {
        let p = points[0];
        unsafe { Ellipse(dc, p.x - width / 2, p.y - width / 2, p.x + (width + 1) / 2, p.y + (width + 1) / 2); }
    } else {
        for pair in points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            unsafe { MoveToEx(dc, a.x, a.y, null_mut()); LineTo(dc, b.x, b.y); }
            if stroke.tool == Tool::Brush {
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let len = ((dx * dx + dy * dy) as f64).sqrt().max(1.0);
                let offset = (width / 3).max(2) as f64;
                for sign in [-1.0, 1.0] {
                    let side_pen = unsafe { CreatePen(PS_SOLID, 1, lighten(color)) };
                    let old = unsafe { SelectObject(dc, side_pen) };
                    let ox = (-dy as f64 / len * offset * sign).round() as i32;
                    let oy = (dx as f64 / len * offset * sign).round() as i32;
                    unsafe { MoveToEx(dc, a.x + ox, a.y + oy, null_mut()); LineTo(dc, b.x + ox, b.y + oy); SelectObject(dc, old); DeleteObject(side_pen); }
                }
            }
        }
        for p in &points {
            unsafe { Ellipse(dc, p.x - width / 2, p.y - width / 2, p.x + (width + 1) / 2, p.y + (width + 1) / 2); }
        }
    }
    unsafe { SelectObject(dc, old_pen); SelectObject(dc, old_brush); DeleteObject(pen); DeleteObject(brush); }
}

unsafe fn paint(hwnd: Hwnd, app: &App) {
    let mut ps = PaintStruct {
        hdc: null_mut(), erase: 0, paint: WinRect::default(), restore: 0, inc_update: 0, reserved: [0; 32],
    };
    let screen_dc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut client = WinRect::default();
    unsafe { GetClientRect(hwnd, &mut client); }
    let dc = unsafe { CreateCompatibleDC(screen_dc) };
    let bitmap = unsafe { CreateCompatibleBitmap(screen_dc, client.right.max(1), client.bottom.max(1)) };
    let old_bitmap = unsafe { SelectObject(dc, bitmap) };
    unsafe { SetBkMode(dc, TRANSPARENT); }
    let layout = Layout::new(client.right, client.bottom);
    let theme = app.theme.colors();
    unsafe { fill(dc, Rect { left: 0, top: 0, right: client.right, bottom: client.bottom }, theme.background); }
    unsafe { fill(dc, Rect { left: 0, top: 0, right: client.right, bottom: 166 }, theme.toolbar); }
    unsafe { fill(dc, Rect { left: 0, top: 165, right: client.right, bottom: 166 }, theme.divider); }
    unsafe { text(dc, 24, 17, "COLOR STUDIO", theme.heading); }
    unsafe { text(dc, 24, 42, "MAKE SOMETHING BRIGHT", theme.muted); }

    let tool_labels = ["Pencil", "Pen", "Brush", "Eraser"];
    for (i, rect) in layout.tools.iter().enumerate() {
        unsafe { button(dc, *rect, tool_labels[i], app.tool as usize == i, false, theme); }
    }
    let smooth_label = if app.smooth { "Smooth: On" } else { "Smooth: Off" };
    unsafe { button(dc, layout.smooth, smooth_label, app.smooth, false, theme); }
    unsafe { button(dc, layout.undo, "Undo", false, false, theme); }
    unsafe { button(dc, layout.save, "Save", false, true, theme); }
    unsafe { button(dc, layout.clear, "Clear", false, false, theme); }

    unsafe { text(dc, 24, 88, "SIZE", theme.muted); }
    let slider_pen = unsafe { CreatePen(PS_SOLID, 4, theme.button_edge) };
    let old_slider_pen = unsafe { SelectObject(dc, slider_pen) };
    let slider_start = layout.slider.left + 10;
    let slider_end = layout.slider.right - 10;
    unsafe { MoveToEx(dc, slider_start, 96, null_mut()); LineTo(dc, slider_end, 96); }
    let active_pen = unsafe { CreatePen(PS_SOLID, 4, theme.accent) };
    unsafe { SelectObject(dc, active_pen); MoveToEx(dc, slider_start, 96, null_mut()); LineTo(dc, slider_x(&layout, app.size), 96); }
    let knob_brush = unsafe { CreateSolidBrush(theme.accent) };
    unsafe { SelectObject(dc, knob_brush); Ellipse(dc, slider_x(&layout, app.size) - 8, 88, slider_x(&layout, app.size) + 9, 105); }
    unsafe { SelectObject(dc, old_slider_pen); DeleteObject(slider_pen); DeleteObject(active_pen); DeleteObject(knob_brush); }
    unsafe { text(dc, layout.slider.right + 8, 88, &format!("{} px", app.size), theme.text); }
    unsafe { text(dc, client.right - 337, 88, "THEME", theme.muted); }
    for (i, rect) in layout.themes.iter().enumerate() {
        let choice = [Theme::Light, Theme::Night, Theme::Candy][i];
        unsafe { button(dc, *rect, choice.name(), app.theme == choice, false, theme); }
    }

    unsafe { text(dc, 24, 108, "COLORS", theme.muted); }
    for (i, rect) in layout.colors.iter().enumerate() {
        let selected = PALETTE[i] == app.color;
        let border = if selected { theme.selected_edge } else { theme.button_edge };
        let pen = unsafe { CreatePen(PS_SOLID, if selected { 2 } else { 1 }, border) };
        let brush = unsafe { CreateSolidBrush(PALETTE[i]) };
        let old_pen = unsafe { SelectObject(dc, pen) };
        let old_brush = unsafe { SelectObject(dc, brush) };
        unsafe { RoundRect(dc, rect.left, rect.top, rect.right, rect.bottom, 6, 6); }
        unsafe { SelectObject(dc, old_pen); SelectObject(dc, old_brush); DeleteObject(pen); DeleteObject(brush); }
    }

    let page = layout.canvas;
    unsafe { fill(dc, Rect { left: page.left + 1, top: page.top + 3, right: page.right + 1, bottom: page.bottom + 3 }, theme.shadow); }
    unsafe { fill(dc, page, 0x00FFFFFF); }
    let edge = unsafe { CreateSolidBrush(theme.canvas_edge) };
    unsafe { FrameRect(dc, &page.win(), edge); DeleteObject(edge); }
    let saved_dc = unsafe { SaveDC(dc) };
    unsafe { IntersectClipRect(dc, page.left, page.top, page.right, page.bottom); }
    let previous = unsafe { SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT)) };
    for stroke in &app.strokes { unsafe { draw_stroke(dc, stroke); } }
    if let Some(stroke) = &app.active { unsafe { draw_stroke(dc, stroke); } }
    unsafe { SelectObject(dc, previous); RestoreDC(dc, saved_dc); }

    let footer_top = client.bottom - 34;
    unsafe { text(dc, 24, footer_top + 9, app.status.as_str(), theme.footer); }
    let selection = format!("{}  ·  {}", app.tool.name(), ["Small", "Medium", "Large"][app.size_index]);
    unsafe { text(dc, (client.right - 180).max(24), footer_top + 9, &selection, theme.footer); }
    unsafe {
        BitBlt(screen_dc, 0, 0, client.right, client.bottom, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old_bitmap);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn window_proc(hwnd: Hwnd, msg: u32, wparam: Wparam, lparam: Lparam) -> Lresult {
    if msg == WM_NCCREATE {
        let create = unsafe { &*(lparam as *const CreateStructW) };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.create_params as isize); }
        return 1;
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App };
    if msg == WM_CREATE { return 0; }
    if ptr.is_null() { return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }; }
    let app = unsafe { &mut *ptr };
    match msg {
        WM_GETMINMAXINFO => {
            let info = unsafe { &mut *(lparam as *mut MinMaxInfo) };
            info.min_track_size.x = 1000;
            info.min_track_size.y = 560;
            0
        }
        WM_SIZE => {
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_PAINT => { unsafe { paint(hwnd, app); } 0 }
        WM_LBUTTONDOWN => {
            let mut client = WinRect::default();
            unsafe { GetClientRect(hwnd, &mut client); }
            let layout = Layout::new(client.right, client.bottom);
            let point = Point { x: (lparam as u16 as i16) as i32, y: ((lparam >> 16) as u16 as i16) as i32 };
            if let Some(i) = layout.tools.iter().position(|r| r.contains(point)) {
                app.tool = [Tool::Pencil, Tool::Pen, Tool::Brush, Tool::Eraser][i];
            } else if layout.smooth.contains(point) {
                app.smooth = !app.smooth;
                app.status = if app.smooth { "Smooth strokes are on." } else { "Smooth strokes are off." }.to_owned();
            } else if layout.slider.contains(point) {
                app.size = slider_value(&layout, point.x);
                app.size_index = if app.size < 18 { 0 } else if app.size < 34 { 1 } else { 2 };
                app.dragging_slider = true;
                unsafe { SetCapture(hwnd); }
            } else if let Some(i) = layout.themes.iter().position(|r| r.contains(point)) {
                app.theme = [Theme::Light, Theme::Night, Theme::Candy][i];
            } else if let Some(i) = layout.colors.iter().position(|r| r.contains(point)) {
                app.color = PALETTE[i];
            } else if layout.undo.contains(point) {
                app.undo();
            } else if layout.save.contains(point) {
                app.save(hwnd, &layout);
            } else if layout.clear.contains(point) {
                app.strokes.clear();
                app.active = None;
                app.status = "Canvas cleared. Pick a color and start again!".to_owned();
            } else if layout.canvas.contains(point) {
                app.active = Some(app.make_stroke(point));
                unsafe { SetCapture(hwnd); }
            }
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_MOUSEMOVE if (app.active.is_some() || app.dragging_slider) && unsafe { GetCapture() == hwnd } => {
            let point = Point { x: (lparam as u16 as i16) as i32, y: ((lparam >> 16) as u16 as i16) as i32 };
            if app.dragging_slider {
                let mut client = WinRect::default();
                unsafe { GetClientRect(hwnd, &mut client); }
                let layout = Layout::new(client.right, client.bottom);
                app.size = slider_value(&layout, point.x);
                app.size_index = if app.size < 18 { 0 } else if app.size < 34 { 1 } else { 2 };
            } else if let Some(stroke) = &mut app.active {
                if let Some(last) = stroke.points.last() {
                    if last.x != point.x || last.y != point.y { stroke.points.push(point); }
                }
            }
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_LBUTTONUP if app.active.is_some() || app.dragging_slider => {
            if let Some(stroke) = app.active.take() { app.strokes.push(stroke); }
            app.dragging_slider = false;
            unsafe { ReleaseCapture(); InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_KEYDOWN => {
            let ctrl = unsafe { GetKeyState(VK_CONTROL) } < 0;
            if ctrl && wparam == VK_Z {
                app.undo(); unsafe { InvalidateRect(hwnd, null(), 0); } 0
            } else if ctrl && wparam == VK_S {
                let mut client = WinRect::default(); unsafe { GetClientRect(hwnd, &mut client); }
                let layout = Layout::new(client.right, client.bottom);
                app.save(hwnd, &layout); unsafe { InvalidateRect(hwnd, null(), 0); } 0
            } else if wparam == VK_DELETE {
                app.strokes.clear(); app.status = "Canvas cleared.".to_owned();
                unsafe { InvalidateRect(hwnd, null(), 0); } 0
            } else { unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) } }
        }
        WM_DESTROY => { unsafe { PostQuitMessage(0); } 0 }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn bmp_color(buffer: &mut [u8], width: usize, height: usize, x: i32, y: i32, color: u32) {
    if x < 0 || y < 0 || x as usize >= width || y as usize >= height { return; }
    let offset = (y as usize * width + x as usize) * 3;
    buffer[offset] = ((color >> 16) & 255) as u8;
    buffer[offset + 1] = ((color >> 8) & 255) as u8;
    buffer[offset + 2] = (color & 255) as u8;
}

fn paint_disc(buffer: &mut [u8], width: usize, height: usize, cx: i32, cy: i32, radius: i32, color: u32) {
    let radius = radius.max(1);
    for y in -radius..=radius {
        for x in -radius..=radius {
            if x * x + y * y <= radius * radius { bmp_color(buffer, width, height, cx + x, cy + y, color); }
        }
    }
}

fn write_bmp(path: &str, layout: &Layout, strokes: &[Stroke]) -> std::io::Result<()> {
    let width = (layout.canvas.right - layout.canvas.left).max(1) as usize;
    let height = (layout.canvas.bottom - layout.canvas.top).max(1) as usize;
    let row_size = (width * 3 + 3) & !3;
    let mut pixels = vec![255u8; width * height * 3];
    for stroke in strokes {
        let color = if stroke.tool == Tool::Eraser { 0x00FFFFFF } else { stroke.color };
        let radius = stroke_width(stroke.tool, stroke.size) / 2;
        let coords: Vec<Point> = stroke_points(&stroke.points, stroke.smooth).iter()
            .map(|p| Point { x: p.x - layout.canvas.left, y: p.y - layout.canvas.top }).collect();
        if coords.len() == 1 {
            paint_disc(&mut pixels, width, height, coords[0].x, coords[0].y, radius, color);
        }
        for pair in coords.windows(2) {
            let a = pair[0]; let b = pair[1];
            let dx = b.x - a.x; let dy = b.y - a.y;
            let steps = dx.abs().max(dy.abs()).max(1);
            for step in 0..=steps {
                if stroke.tool == Tool::Pencil && step % 3 == 1 { continue; }
                let x = a.x + dx * step / steps;
                let y = a.y + dy * step / steps;
                paint_disc(&mut pixels, width, height, x, y, radius, color);
            }
        }
    }

    let image_size = row_size * height;
    let mut file = File::create(path)?;
    file.write_all(b"BM")?;
    file.write_all(&((54 + image_size) as u32).to_le_bytes())?;
    file.write_all(&[0; 4])?;
    file.write_all(&54u32.to_le_bytes())?;
    file.write_all(&40u32.to_le_bytes())?;
    file.write_all(&(width as i32).to_le_bytes())?;
    file.write_all(&(height as i32).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&24u16.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&(image_size as u32).to_le_bytes())?;
    file.write_all(&[0; 16])?;
    let padding = [0u8; 3];
    for y in (0..height).rev() {
        let row_start = y * width * 3;
        file.write_all(&pixels[row_start..row_start + width * 3])?;
        let pad = row_size - width * 3;
        file.write_all(&padding[..pad])?;
    }
    Ok(())
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide_null("GigaDrawSupafastWindow");
        let class = WndClassW {
            style: 0,
            wnd_proc: Some(window_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
            background: null_mut(),
            menu_name: null(),
            class_name,
        };
        if RegisterClassW(&class) == 0 { return; }
        let mut app = Box::new(App::default());
        let hwnd = CreateWindowExW(
            0,
            class_name,
            wide_null("Color Studio — Giga Draw Supafast"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1180,
            820,
            null_mut(),
            null_mut(),
            instance,
            (&mut *app as *mut App).cast(),
        );
        if hwnd.is_null() { return; }
        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);
        let mut message: Msg = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
