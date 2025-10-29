#![allow(non_snake_case)]
#![warn(clippy::pedantic)]
#![allow(clippy::trivially_copy_pass_by_ref)]
#![allow(clippy::manual_assert)]
#![allow(clippy::used_underscore_binding)]

use bindings_common::license_validator::license_manager;
use catch_panic::catch_panic;
use jni::{
    objects::{JClass, JString},
    sys::{jboolean, jstring},
    JNIEnv,
};

use crate::new_java_string;

#[no_mangle]
#[catch_panic]
pub extern "system" fn Java_com_evinced_a11y_validator_wrapper_LicenseManager_doSetupServiceIdAndSecret(
    env: JNIEnv,
    _: JClass,
    id_jstr: JString,
    secret_jstr: JString,
) {
    let id = env.get_string(id_jstr).unwrap().into();
    let secret = env.get_string(secret_jstr).ok().map(Into::into);
    license_manager::global().setup_id_and_secret(id, secret);
    println!("license_manager setup_id_and_secret done");
}

#[no_mangle]
#[catch_panic(default = "std::ptr::null_mut()")]
pub extern "system" fn Java_com_evinced_a11y_validator_wrapper_LicenseManager_doSetupToken(
    env: JNIEnv,
    _class: JClass,
    token_jstr: JString,
) -> jstring {
    let token = env.get_string(token_jstr).ok().map(Into::into);
    let status = license_manager::global().setup_token(token);
    new_java_string(&env, &status.to_string()).unwrap_or_else(|null| null)
}

#[no_mangle]
#[catch_panic(default = "std::ptr::null_mut()")]
pub extern "system" fn Java_com_evinced_a11y_validator_wrapper_LicenseManager_doFetchLicenseStatus(
    env: JNIEnv,
    _: JClass,
) -> jstring {
    license_manager::global()
        .fetch_license_status()
        .map(|rust_status| new_java_string(&env, &rust_status.to_string()).unwrap())
        .expect("Cannot fetch the license status with the user credentials provided.")
}

#[no_mangle]
#[catch_panic]
pub extern "system" fn Java_com_evinced_a11y_validator_wrapper_LicenseManager_doSetDevMode(
    _env: JNIEnv,
    _class: JClass,
    dev_mode: jboolean,
) {
    license_manager::set_dev_mode(dev_mode != 0);
}