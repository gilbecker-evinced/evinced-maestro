#![allow(non_snake_case)]
#![warn(clippy::pedantic)]
#![allow(clippy::trivially_copy_pass_by_ref)]
#![allow(clippy::manual_assert)]
#![allow(clippy::used_underscore_binding)]

use std::mem::ManuallyDrop;
use bindings_common::engine::init_options::InitOptions;
use bindings_common::engine::Builder;
use catch_panic::catch_panic;
use jni::{
    objects::{JClass, JString},
    sys::jlong,
    JNIEnv,
};

use crate::from_nonnull_ptr;

#[no_mangle]
#[catch_panic]
pub extern "system" fn Java_com_evinced_a11y_validator_wrapper_EngineBuilder_createBuilderHandle(
    env: JNIEnv,
    _: JClass,
) -> jlong {
    let builder = ManuallyDrop::new(Builder::default());

    Box::into_raw(Box::new(builder)) as jlong
}

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_EngineBuilder_destroyBuilderHandle(
    env: JNIEnv,
    _: JClass,
    builder_ptr: jlong,
) {
    let builder = from_nonnull_ptr(builder_ptr as *mut Builder);

    ManuallyDrop::into_inner(builder);
}

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_EngineBuilder_setInitOptions(
    env: JNIEnv,
    _: JClass,
    builder_ptr: jlong,
    init_options_jstr: JString,
) {
    let mut builder: ManuallyDrop<Box<Builder>> = from_nonnull_ptr(builder_ptr as *mut Builder);

    let init_options_str: String = env.get_string(init_options_jstr).unwrap().into();
    let init_options: InitOptions =
        serde_json::from_str(init_options_str.as_str()).expect("Couldn't parse options.");

    builder.init_options(init_options);
}

#[no_mangle]
#[catch_panic]
pub unsafe extern "system" fn Java_com_evinced_a11y_validator_wrapper_EngineBuilder_buildEngine(
    env: JNIEnv,
    _: JClass,
    builder_ptr: jlong,
) -> jlong {
    let builder = from_nonnull_ptr(builder_ptr as *mut Builder);
    let engine = builder.build();

    Box::into_raw(Box::new(engine)) as jlong
}
