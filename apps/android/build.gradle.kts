plugins {
    alias(libs.plugins.android.application) apply false
    // Android's plugin compiles Kotlin itself; naming Kotlin here is what picks its version.
    alias(libs.plugins.kotlin.android) apply false
    alias(libs.plugins.kotlin.compose) apply false
}
