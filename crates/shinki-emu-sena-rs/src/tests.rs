use super::*;

#[test]
fn query_rejects_incompatible_versions_without_returning_a_table() {
    unsafe {
        let mut output = &API as *const _;
        assert_eq!(QUERY(ABI_VERSION + 1, &mut output), UNSUPPORTED);
        assert!(output.is_null());
    }
}

fn initialize_test_diagnostics() {
    let diagnostics = Diagnostics {
        header: Header::of::<Diagnostics>(),
        context: std::ptr::null_mut(),
        emit: Some(emit),
        flush: Some(flush),
    };
    unsafe extern "C" fn emit(_: *mut c_void, _: *const LogRecord) {}
    unsafe extern "C" fn flush(_: *mut c_void) {}
    assert_eq!(unsafe { initialize(&diagnostics, std::ptr::null_mut()) }, OK);
}

#[test]
fn descriptor_and_startup_schema_satisfy_the_abi_contract() {
    initialize_test_diagnostics();
    let runtime: serde_json::Value =
        serde_json::from_str(include_str!("../../../.shinki/runtime.json")).unwrap();
    assert_eq!(runtime["android_context"], "required");
    unsafe {
        let mut descriptor = std::mem::zeroed::<Descriptor>();
        let mut api = std::ptr::null();
        assert_eq!(QUERY(ABI_VERSION, &mut api), OK);
        assert!(!api.is_null());
        let api = &*api;
        let mut extension = std::ptr::null();
        assert_eq!(
            api.extension.unwrap()(Bytes::new(b"shinki.emu.multi_core"), 1, &mut extension),
            UNSUPPORTED,
        );
        assert!(extension.is_null());
        let context = api.extension.unwrap()(
            Bytes::new(b"shinki.emu.android_context"),
            1,
            &mut extension,
        );
        if cfg!(target_os = "android") {
            assert_eq!(context, OK);
            assert!(!extension.is_null());
        } else {
            assert_eq!(context, UNSUPPORTED);
            assert!(extension.is_null());
        }
        assert_eq!(api.describe.unwrap()(&mut descriptor, std::ptr::null_mut()), OK);
        assert_eq!(descriptor.validate(), Ok(()));
        let text = |value: Bytes| value.text(256).unwrap();
        assert_eq!(runtime["display_name"], text(descriptor.display_name));
        assert_eq!(
            runtime["implementations"],
            serde_json::json!([{
                "plugin_id": text(descriptor.plugin_id),
                "family_id": text(descriptor.family_id),
            }]),
        );
        let schema =
            std::slice::from_raw_parts(descriptor.configuration, descriptor.configuration_count);
        assert_eq!(validate_config(schema, &[]), Ok(()));
    }
}

#[test]
fn render_extent_requests_stay_within_declared_range() {
    let capabilities = true;
    assert_eq!(config::RENDER.validate(capabilities), Ok(()));
    assert_eq!(
        config::RENDER.validate_request(capabilities, Extent::default()),
        Ok(())
    );
    assert_eq!(
        config::RENDER.validate_request(
            capabilities,
            Extent {
                width: 3840,
                height: 320
            }
        ),
        Ok(())
    );
    assert_eq!(
        config::RENDER.validate_request(
            capabilities,
            Extent {
                width: 3841,
                height: 720
            }
        ),
        Err(INVALID_ARGUMENT)
    );
    assert_eq!(
        config::RENDER.validate_request(
            capabilities,
            Extent {
                width: 1280,
                height: 319
            }
        ),
        Err(INVALID_ARGUMENT)
    );
}

#[test]
fn startup_schema_rejects_unknown_and_invalid_values() {
    unsafe {
        assert_eq!(validate_config(&config::SCHEMA.0, &[]), Ok(()));
        let mut entry = ConfigEntry {
            id: text("text_language"),
            value: ConfigValue {
                kind: VALUE_ENUM,
                reserved: 0,
                integer: 0,
                number: 0.0,
                text: text("tc"),
            },
        };
        assert_eq!(validate_config(&config::SCHEMA.0, &[entry]), Ok(()));
        entry.value.text = text("en");
        assert!(validate_config(&config::SCHEMA.0, &[entry]).is_err());
        entry.value.text = text("jp");
        entry.id = text("raster_width");
        assert!(validate_config(&config::SCHEMA.0, &[entry]).is_err());
    }
}

#[test]
fn released_cpu_lease_needs_no_session_or_device() {
    let pixels = Arc::new(vec![17, 31, 47, 255]);
    let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let lease = lease_cpu(&pixels, &count, |frame| frame.as_slice()).unwrap();
    assert_eq!(count.load(Ordering::Acquire), 1);
    drop(pixels);
    // SAFETY: the consumer owns the only live lease until release.
    unsafe {
        assert_eq!(lease.pixels.as_slice(4).unwrap(), &[17, 31, 47, 255]);
        lease.release.unwrap()(lease.owner);
    }
    assert_eq!(count.load(Ordering::Acquire), 0);
}

#[test]
fn raster_configuration_is_independent_of_logical_extent() {
    let settings = config::Settings {
        root: "unused-test-path".into(),
        width: 1920,
        height: 1080,
        language: pal_vm::TextLang::Jp,
    };
    let info = config::surface(&settings, 1280, 720);
    assert_eq!(info.validate(), Ok(()));
    assert_eq!(
        info.logical,
        Extent {
            width: 1280,
            height: 720
        }
    );
    assert_eq!(
        info.raster,
        Extent {
            width: 1920,
            height: 1080
        }
    );
    assert_eq!(info.stride, 7680);
}

#[test]
fn probe_requires_a_real_startup_script_and_does_not_write_saves() {
    initialize_test_diagnostics();

    let directory = std::env::temp_dir().join(format!("sena-probe-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let root = directory.join("game");
    let assets = root.join("assets");
    let script_path = assets.join("Script.src");
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(&assets).unwrap();
    std::fs::write(root.join("archive.dat"), b"assets").unwrap();
    let check = |expected| {
        let mut result = std::mem::MaybeUninit::<ProbeResult>::uninit();
        unsafe {
            assert_eq!(
                probe(
                    Bytes::new(root.to_str().unwrap().as_bytes()),
                    result.as_mut_ptr(),
                    std::ptr::null_mut(),
                ),
                expected
            );
            let result = result.assume_init();
            if expected == OK {
                assert_eq!(result.game_id.text(8).unwrap(), "12345678");
                assert_eq!(result.format.text(64).unwrap(), "softpal.sv20");
            } else {
                assert_eq!(result.game_id.len, 0);
            }
        }
        assert!(!root.join("save").exists());
    };
    let mut script = *b"Sv20\x78\x56\x34\x12\x0c\x00\x00\x00\x15\x00\x01\x00";
    std::fs::write(&script_path, script).unwrap();
    check(OK);
    script[8] = 16;
    std::fs::write(&script_path, script).unwrap();
    check(NO_MATCH);
    std::fs::remove_file(script_path).unwrap();
    std::fs::write(root.join("koikake.exe"), []).unwrap();
    std::fs::write(root.join("Game.exe"), []).unwrap();
    std::fs::write(root.join("steam_appid.txt"), b"2242710").unwrap();
    check(NO_MATCH);
    script[8] = 12;
    std::fs::write(directory.join("Script.src"), script).unwrap();
    std::fs::write(root.join("archive.dat"), b"..").unwrap();
    check(NO_MATCH);
    std::fs::remove_dir_all(directory).unwrap();
}
