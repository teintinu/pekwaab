package com.pekwaab.app.data.local

import android.content.Context
import androidx.room.Database
import androidx.room.Room
import androidx.room.RoomDatabase

@Database(
    entities = [
        CachedVehicleEntity::class,
        CachedHazardEntity::class,
        PendingHazardReportEntity::class,
        CachedEstimateEntity::class,
    ],
    version = 1,
    exportSchema = false,
)
abstract class PekwaabDatabase : RoomDatabase() {

    abstract fun cacheDao(): CacheDao

    companion object {
        private const val NAME = "pekwaab.db"

        @Volatile
        private var instance: PekwaabDatabase? = null

        fun get(context: Context): PekwaabDatabase =
            instance ?: synchronized(this) {
                instance ?: Room.databaseBuilder(context.applicationContext, PekwaabDatabase::class.java, NAME)
                    .fallbackToDestructiveMigration(dropAllTables = true)
                    .build()
                    .also { instance = it }
            }
    }
}
