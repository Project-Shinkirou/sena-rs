use shinki_emu_abi::*;
use pal_vm::TextLang;
use std::path::{Path, PathBuf};

pub const fn text(value: &'static str) -> Bytes {
    Bytes {
        data: value.as_ptr(),
        len: value.len(),
    }
}
struct Choices([Bytes; 3]);
// All pointers refer to immutable library-lifetime strings.
unsafe impl Sync for Choices {}
static LANGUAGES: Choices = Choices([text("jp"), text("cn"), text("tc")]);
static LANGUAGE_LABELS: Choices = Choices([text("日文"), text("简体中文"), text("繁体中文")]);
pub struct Schema(pub [ConfigField; 2]);
unsafe impl Sync for Schema {}
pub static SCHEMA: Schema = Schema([ConfigField {
    id: text("text_language"),
    label: text("文本语言"),
    group: text("语言"),
    default_value: ConfigValue {
        kind: VALUE_ENUM,
        reserved: 0,
        integer: 0,
        number: 0.0,
        text: text("jp"),
    },
    integer_min: 0,
    integer_max: 0,
    number_min: 0.0,
    number_max: 0.0,
    max_bytes: 0,
    flags: 0,
    choices: LANGUAGES.0.as_ptr(),
    choice_count: 3,
    description: text("选择游戏读取的原生文本与字体语言，需要游戏资源包含对应语言，启动时生效。"),
    choice_labels: LANGUAGE_LABELS.0.as_ptr(),
    step: 0.0,
    unit: Bytes::EMPTY,
}, shinki_emu_kira_output::field()]);
pub const DEFAULT_RASTER: Extent = Extent {
    width: 1280,
    height: 720,
};
pub const RENDER: RenderExtentSupport = RenderExtentSupport {
    min: Extent {
        width: 320,
        height: 320,
    },
    max: Extent {
        width: 3840,
        height: 3840,
    },
    default: DEFAULT_RASTER,
    flags: 0,
    reserved: 0,
};
#[derive(Clone)]
pub struct Settings {
    pub root: PathBuf,
    pub width: u32,
    pub height: u32,
    pub language: TextLang,
}
impl Settings {
    pub unsafe fn read(request: &OpenRequest) -> Result<Self, Status> {
        let values = unsafe {
            borrowed_array(request.configuration, request.configuration_count, MAX_CONFIG_FIELDS)?
        };
        unsafe { validate_config(&SCHEMA.0, values) }.map_err(|_| INVALID_ARGUMENT)?;
        RENDER.validate_request(true, request.render_extent)?;
        let raster = if request.render_extent == Extent::default() {
            DEFAULT_RASTER
        } else {
            request.render_extent
        };
        let mut result = Self {
            root: game_root(unsafe { request.game_path.text(32768)? }),
            width: raster.width,
            height: raster.height,
            language: TextLang::Jp,
        };
        let mut audio = "native";
        for entry in values {
            match unsafe { entry.id.text(128)? } {
                "headless_audio_device" => audio = unsafe { entry.value.text.text(128)? },
                "text_language" => {
                    result.language = match unsafe { entry.value.text.text(128)? } {
                        "jp" => TextLang::Jp,
                        "cn" => TextLang::Cn,
                        "tc" => TextLang::Tc,
                        _ => return Err(INVALID_ARGUMENT),
                    }
                }
                _ => return Err(INVALID_ARGUMENT),
            }
        }
        if !shinki_emu_kira_output::validate(audio) {
            return Err(INVALID_ARGUMENT);
        }
        Ok(result)
    }
}
pub fn game_root(path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_file() {
        path.parent().unwrap_or(path).to_path_buf()
    } else {
        path.to_path_buf()
    }
}
pub fn surface(settings: &Settings, width: u32, height: u32) -> SurfaceInfo {
    SurfaceInfo {
        kind: SURFACE_CPU,
        pixel_format: PIXEL_RGBA8,
        color: COLOR_SRGB,
        alpha: ALPHA_OPAQUE,
        rows: ROWS_TOP_DOWN,
        logical: Extent { width, height },
        raster: Extent {
            width: settings.width,
            height: settings.height,
        },
        stride: u64::from(settings.width) * 4,
    }
}

#[test]
fn clocked_output_requires_isolated_selection() {
    let field = shinki_emu_kira_output::field();
    let entry = ConfigEntry {
        id: field.id,
        value: ConfigValue {
            text: Bytes::from_static(b"nullaudiodevice"),
            ..field.default_value
        },
    };
    // SAFETY: only nullable pointers, integer fields and lengths in the empty request.
    let mut request: OpenRequest = unsafe { std::mem::zeroed() };
    request.game_path = Bytes::from_static(b"fixture");
    request.configuration = &entry;
    request.configuration_count = 1;
    // SAFETY: the request borrows the live entry and static strings above.
    assert_eq!(
        unsafe { Settings::read(&request) }.is_ok(),
        shinki_emu_kira_output::requested()
    );
}
