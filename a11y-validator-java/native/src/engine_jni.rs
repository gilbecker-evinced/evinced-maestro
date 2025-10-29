#![allow(non_snake_case)]
#![warn(clippy::pedantic)]
#![allow(clippy::trivially_copy_pass_by_ref)]
#![allow(clippy::manual_assert)]
#![allow(clippy::used_underscore_binding)]

use std::{mem::ManuallyDrop, path::PathBuf, str::FromStr};

use crate::{from_nonnull_ptr, new_java_string};
use bindings_common::{
    engine::{api::RawValidateInput, api::ValidateOptions, init_options::InitOptions, Engine},
    entities::{ProductType, TestEngineType},
};
use catch_panic::catch_panic;
use cfg_if::cfg_if;
use jni::{
    objects::{JClass, JString},
    sys::{jboolean, jlong, jstring, JNI_FALSE},
    JNIEnv,
};

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_Engine_destroyEngineHandle(
    env: JNIEnv,
    _: JClass,
    engine_ptr: jlong,
) {
    let engine: ManuallyDrop<Box<Engine>> = from_nonnull_ptr(engine_ptr as *mut Engine);

    ManuallyDrop::into_inner(engine);
}

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_Engine_doSetInitOptions(
    env: JNIEnv,
    _: JClass,
    engine_ptr: jlong,
    options: JString,
) {
    let init_options: String = env.get_string(options).unwrap().into();

    let mut engine: ManuallyDrop<Box<Engine>> = from_nonnull_ptr(engine_ptr as *mut Engine);
    let init_options = init_options.as_str();
    let init_options: InitOptions =
        serde_json::from_str(init_options).expect("Couldn't parse options.");
    let init_options = init_options.clone();

    engine.set_init_options(init_options);
}

#[no_mangle]
#[catch_panic(default = "std::ptr::null_mut()")]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_Engine_doValidate(
    env: JNIEnv,
    _: JClass,
    engine_ptr: jlong,
    payload_jstr: JString,
    baseline_file_path: JString,
    test_engine_type_jstr: JString,
    report_file_path: JString,
    html_report_file_path: JString,
    session_file_path: JString,
    screenshot_dir_path: JString,
    sdk_type_jstr: JString,
    mobile_dashboard_upload: jboolean,
) -> jstring {
    // TODO: Configure me in Cargo.toml or cargo compile flags
    //     #[cfg(feature = "logging")]
    //     super::tracing_init::tracing_init();

    let env = &env;

    let engine: ManuallyDrop<Box<Engine>> = from_nonnull_ptr(engine_ptr as *mut Engine);

    let json: String = env.get_string(payload_jstr).unwrap().into();
    let test_engine_type_str: String = env.get_string(test_engine_type_jstr).unwrap().into();
    let test_engine_type =
        TestEngineType::from_str(&test_engine_type_str).expect("Invalid test engine type.");

    let baseline_file_path = env
            .get_string(baseline_file_path)
            .ok()
            .map(String::from)
            .map(PathBuf::from);

    let baseline_file_path = baseline_file_path
            .as_ref()
            .map(|p| p.as_path());

    let report_file_path = env
        .get_string(report_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let html_report_file_path = env
        .get_string(html_report_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let screenshot_dir_path = env
        .get_string(screenshot_dir_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from);

    let session_file_path = env
        .get_string(session_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let sdk_type = ProductType::from_str(&String::from(env.get_string(sdk_type_jstr).unwrap()))
        .expect("Invalid sdk type.");

    let mobile_dashboard_upload = mobile_dashboard_upload != JNI_FALSE;

    let validate_options = ValidateOptions {
        test_engine_type,
        baseline_report: baseline_file_path.as_deref(),
        report_file_path: report_file_path.as_path(),
        html_report_file_path: html_report_file_path.as_path(),
        screenshot_directory_path: screenshot_dir_path.as_deref(),
        session_file_path: session_file_path.as_path(),
        sdk_type,
        mobile_dashboard_upload,
        version: env!("CARGO_PKG_VERSION"),
    };

    let raw_input: RawValidateInput =
        serde_json::from_str(json.as_str()).expect("Couldn't parse input.");

    let ci_output = &engine.validate_v2(&raw_input, &validate_options).unwrap();

    let json_string = serde_json::to_string(&ci_output).unwrap();
    new_java_string(env, json_string.as_str()).unwrap_or_else(|null| null)
}

#[no_mangle]
#[catch_panic(default = "std::ptr::null_mut()")]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_Engine_doValidateOld(
    env: JNIEnv,
    _: JClass,
    engine_ptr: jlong,
    payload_jstr: JString,
    baseline_file_path: JString,
    test_engine_type_jstr: JString,
    report_file_path: JString,
    html_report_file_path: JString,
    session_file_path: JString,
    screenshot_dir_path: JString,
    sdk_type_jstr: JString,
    mobile_dashboard_upload: jboolean,
) -> jstring {
    // TODO: Configure me in Cargo.toml or cargo compile flags
    //#[cfg(feature = "logging")]
    //super::tracing_init::tracing_init();

    let env = &env;

    let engine: ManuallyDrop<Box<Engine>> = from_nonnull_ptr(engine_ptr as *mut Engine);

    let json: String = env.get_string(payload_jstr).unwrap().into();
    let test_engine_type_str: String = env.get_string(test_engine_type_jstr).unwrap().into();
    let test_engine_type =
        TestEngineType::from_str(&test_engine_type_str).expect("Invalid test engine type.");

    let baseline_file_path = env
            .get_string(baseline_file_path)
            .ok()
            .map(String::from)
            .map(PathBuf::from);

    let baseline_file_path = baseline_file_path
            .as_ref()
            .map(|p| p.as_path());

    let report_file_path = env
        .get_string(report_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let html_report_file_path = env
        .get_string(html_report_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let screenshot_dir_path = env
        .get_string(screenshot_dir_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from);

    let session_file_path = env
        .get_string(session_file_path)
        .ok()
        .map(String::from)
        .map(PathBuf::from)
        .unwrap();

    let sdk_type = ProductType::from_str(&String::from(env.get_string(sdk_type_jstr).unwrap()))
        .expect("Invalid sdk type.");

    let mobile_dashboard_upload = mobile_dashboard_upload != JNI_FALSE;

    let ci_output = &engine
            .validate(
                &json,
                baseline_file_path,
                test_engine_type,
                &report_file_path,
                &html_report_file_path,
                screenshot_dir_path.as_deref(),
                &session_file_path,
                sdk_type,
                mobile_dashboard_upload,
                env!("CARGO_PKG_VERSION"),
            )
            .unwrap();

    let json_string = serde_json::to_string(&ci_output).unwrap();
    new_java_string(env, json_string.as_str()).unwrap_or_else(|null| null)
}

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_Engine_doSendGenericEvent(
    env: JNIEnv,
    _: JClass,
    engine_ptr: jlong,
    event_type_jni_str: JString,
    event_data_jni_str: JString,
) {
    cfg_if! {
        if #[cfg(feature = "analytics")] {
            let engine: ManuallyDrop<Box<Engine>> = from_nonnull_ptr(engine_ptr as *mut Engine);

            let event_type: String = env
                .get_string(event_type_jni_str)
                .expect("Event type should be a string")
                .into();

            let event_data: String = env
                .get_string(event_data_jni_str)
                .expect("Event data should be a string")
                .into();

            let json_event_data = serde_json::Value::from_str(event_data.as_str())
                .unwrap()
                .as_object()
                .unwrap()
                .clone();

            engine.send_analytics_events(event_type.as_str(), json_event_data)
        }
    }
    // to satisfy cargo clippy unused vars, if analytics feature is off
    let _: JString = event_data_jni_str;
    let _: JString = event_type_jni_str;
    let _: jlong = engine_ptr;
}
