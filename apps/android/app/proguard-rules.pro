# The core is reached through JNA, which looks these up by name.
-dontwarn java.awt.**
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class uniffi.openpianotuner.** { *; }
