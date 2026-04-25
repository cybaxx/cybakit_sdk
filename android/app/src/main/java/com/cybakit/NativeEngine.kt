package com.cybakit

object NativeEngine {

    init {
        System.loadLibrary("cybakit_engine")
    }

    /** Returns "pong" — confirms the native library loaded. */
    external fun ping(): String

    /** Placeholder — replace with real native logic. */
    external fun add(a: Int, b: Int): Int
}
