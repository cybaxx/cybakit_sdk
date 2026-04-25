use jni::objects::JClass;
use jni::sys::{jint, jstring};
use jni::JNIEnv;

/// JNI: ping() -> String
/// Smoke-test that the native library loaded correctly.
#[no_mangle]
pub extern "C" fn Java_com_cybakit_NativeEngine_ping(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string("pong")
        .expect("failed to create string")
        .into_raw()
}

/// JNI: add(a: Int, b: Int) -> Int
/// Placeholder — replace with real logic.
#[no_mangle]
pub extern "C" fn Java_com_cybakit_NativeEngine_add(
    _env: JNIEnv,
    _class: JClass,
    a: jint,
    b: jint,
) -> jint {
    a + b
}
