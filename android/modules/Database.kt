package modules

import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import dev.uxide.Call
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

/** The system's SQLite, for `Database` in src/data/native.rs. The SQL comes from Rust. */
class Database {
    private val open = HashMap<String, SQLiteDatabase>()

    fun run(call: Call) {
        try {
            val database = connection(call)
            val steps = call.arguments.getJSONArray("steps")
            val tables = JSONArray()
            database.beginTransaction()
            try {
                for (index in 0 until steps.length()) tables.put(run(steps.getJSONObject(index), database))
                database.setTransactionSuccessful()
            } finally {
                database.endTransaction()
            }
            call.reply(tables)
        } catch (error: Exception) {
            call.fail(error.message ?: error.toString())
        }
    }

    private fun connection(call: Call): SQLiteDatabase = open.getOrPut(call.string("file")) {
        val file = File(call.activity.filesDir, "SQLite/${call.string("file")}")
        file.parentFile?.mkdirs()
        // A file that cannot be read has to stay as it is: Android would delete it.
        SQLiteDatabase.openDatabase(file.path, null, SQLiteDatabase.CREATE_IF_NECESSARY) { broken ->
            throw IllegalStateException("Plik bazy jest uszkodzony: ${broken.path}")
        }.apply {
            // A rollback journal instead of WAL: the one file then always holds every
            // saved entry, so sharing just that file is a complete backup.
            disableWriteAheadLogging()
            rawQuery("PRAGMA journal_mode = DELETE", null).use { it.moveToFirst() }
        }
    }

    private fun run(step: JSONObject, database: SQLiteDatabase): JSONArray {
        val sql = step.getString("sql")
        val arguments = step.getJSONArray("args")
        val rows = JSONArray()
        if (sql.startsWith("SELECT") || sql.startsWith("PRAGMA")) {
            val texts = Array(arguments.length()) { arguments.getString(it) }
            database.rawQuery(sql, texts).use { cursor ->
                while (cursor.moveToNext()) {
                    rows.put(JSONArray().also { row -> repeat(cursor.columnCount) { row.put(column(cursor, it)) } })
                }
            }
            return rows
        }
        database.compileStatement(sql).use { statement ->
            for (index in 0 until arguments.length()) {
                when (val value = arguments.get(index)) {
                    JSONObject.NULL -> statement.bindNull(index + 1)
                    is Int -> statement.bindLong(index + 1, value.toLong())
                    is Long -> statement.bindLong(index + 1, value)
                    is Number -> statement.bindDouble(index + 1, value.toDouble())
                    else -> statement.bindString(index + 1, value.toString())
                }
            }
            statement.execute()
        }
        return rows
    }

    private fun column(cursor: Cursor, index: Int): Any = when (cursor.getType(index)) {
        Cursor.FIELD_TYPE_INTEGER -> cursor.getLong(index)
        Cursor.FIELD_TYPE_FLOAT -> cursor.getDouble(index)
        Cursor.FIELD_TYPE_NULL -> JSONObject.NULL
        else -> cursor.getString(index)
    }
}
