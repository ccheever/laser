from source_cases import verify as check_sources


def verify(c, oracle):
    base = "app/src/main/java/exact/android/"
    return check_sources(c, oracle, {
        "ACTIVITY": base+"ExactActivity.kt",
        "HTTP": base+"HttpTransport.kt",
        "BACKEND": base+"PlatformHttpEngineBackend.kt",
        "JVM": "tests/jvm/HttpTransportTest.kt",
        "STUB": base+"DeadlineWakeStub.kt",
        "WAKE": base+"clock/DeadlineWake.kt",
        "NATIVE": base+"Native.kt",
        "JNI": "src/jni.rs",
        "BUILD": "build.sh",
    }, ["android_http_settlement_redaction_and_handle_registration_contracts_hold",
        "android_deadline_wake_source_contracts_p9_selection_and_line_caps_hold"], existence=("JVM",))
