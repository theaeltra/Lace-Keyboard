//! JNI bridge for `NativeEngine.kt`. Errors and panics become Java exceptions.

mod protocol;

use jni::errors::{Error, Result};
use jni::objects::{JIntArray, JObject, JString};
use jni::sys::{jfloat, jint, jlong};
use jni::{Env, NativeMethod, native_method};
use lace_core::{Action, Config, Engine, Layout, Touch};

struct Session {
    engine: Engine,
    actions: Vec<Action>,
    encoded: Vec<i32>,
}

impl Session {
    fn run<'local>(
        &mut self,
        env: &mut Env<'local>,
        call: impl FnOnce(&mut Engine, &mut Vec<Action>),
    ) -> Result<JIntArray<'local>> {
        self.actions.clear();
        call(&mut self.engine, &mut self.actions);
        if self.actions.is_empty() {
            return Ok(JIntArray::null());
        }
        protocol::encode(&self.actions, &mut self.encoded);
        let array = env.new_int_array(self.encoded.len())?;
        array.set_region(env, 0, &self.encoded)?;
        Ok(array)
    }
}

/// `handle` must be 0 or a value from `create` that has not been destroyed, and
/// all calls must come from one thread.
fn session<'a>(handle: jlong) -> Result<&'a mut Session> {
    // SAFETY: guaranteed by the caller, see above.
    unsafe { (handle as *mut Session).as_mut() }.ok_or(Error::NullPtr("engine handle"))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn create(layout_json: JString) -> jlong,
};

fn create<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    layout_json: JString<'local>,
) -> Result<jlong> {
    let json = layout_json.try_to_string(env)?;
    let layout = Layout::from_json(&json).map_err(|e| Error::ParseFailed(e.to_string()))?;
    let session = Session {
        engine: Engine::new(layout, Config::default()),
        actions: Vec::new(),
        encoded: Vec::new(),
    };
    Ok(Box::into_raw(Box::new(session)) as jlong)
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn destroy(handle: jlong),
};

fn destroy<'local>(_env: &mut Env<'local>, _this: JObject<'local>, handle: jlong) -> Result<()> {
    if handle != 0 {
        // SAFETY: `handle` came from `Box::into_raw` in `create`, and Kotlin
        // clears its copy so it is destroyed only once.
        drop(unsafe { Box::from_raw(handle as *mut Session) });
    }
    Ok(())
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn resize(handle: jlong, width_dp: jfloat),
};

fn resize<'local>(
    _env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
    width_dp: jfloat,
) -> Result<()> {
    session(handle)?.engine.resize(width_dp);
    Ok(())
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn touch(
        handle: jlong,
        phase: jint,
        pointer: jint,
        x: jfloat,
        y: jfloat,
        time_ms: jlong,
    ) -> jint[],
};

#[allow(clippy::too_many_arguments)]
fn touch<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
    phase: jint,
    pointer: jint,
    x: jfloat,
    y: jfloat,
    time_ms: jlong,
) -> Result<JIntArray<'local>> {
    let phase = protocol::phase(phase)
        .ok_or_else(|| Error::ParseFailed(format!("unknown touch phase {phase}")))?;
    let touch = Touch {
        phase,
        pointer,
        x_dp: x,
        y_dp: y,
        time_ms,
    };
    session(handle)?.run(env, |engine, out| engine.touch(touch, out))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn tick(handle: jlong, now_ms: jlong) -> jint[],
};

fn tick<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
    now_ms: jlong,
) -> Result<JIntArray<'local>> {
    session(handle)?.run(env, |engine, out| engine.tick(now_ms, out))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn next_deadline(handle: jlong) -> jlong,
};

fn next_deadline<'local>(
    _env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
) -> Result<jlong> {
    let deadline = session(handle)?.engine.next_deadline();
    Ok(deadline.unwrap_or(protocol::NO_DEADLINE))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn reset(handle: jlong) -> jint[],
};

fn reset<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
) -> Result<JIntArray<'local>> {
    session(handle)?.run(env, |engine, out| engine.reset(out))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn suggestions(handle: jlong) -> JString,
};

/// The word being typed, then its suggestions, one per line.
fn suggestions<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
) -> Result<JString<'local>> {
    let engine = &session(handle)?.engine;
    let mut lines = vec![engine.word().to_owned()];
    lines.extend(engine.suggestions());
    JString::from_str(env, lines.join("\n"))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn accept(handle: jlong, index: jint) -> jint[],
};

fn accept<'local>(
    env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
    index: jint,
) -> Result<JIntArray<'local>> {
    let index = usize::try_from(index).unwrap_or(usize::MAX);
    session(handle)?.run(env, |engine, out| engine.accept(index, out))
}

const _: NativeMethod = native_method! {
    java_type = "io.github.theaeltra.lace.NativeEngine",
    extern fn forget_word(handle: jlong),
};

fn forget_word<'local>(
    _env: &mut Env<'local>,
    _this: JObject<'local>,
    handle: jlong,
) -> Result<()> {
    session(handle)?.engine.forget_word();
    Ok(())
}
