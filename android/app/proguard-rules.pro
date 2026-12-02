# Keep kotlinx.serialization generated serializers for the API models.
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.**

-keepclassmembers class com.pekwaab.app.data.model.** {
    *** Companion;
}
-keepclasseswithmembers class com.pekwaab.app.data.model.** {
    kotlinx.serialization.KSerializer serializer(...);
}

# Room generated implementations are referenced reflectively.
-keep class * extends androidx.room.RoomDatabase
-dontwarn androidx.room.paging.**
