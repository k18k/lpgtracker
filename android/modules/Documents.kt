package modules

import android.app.Activity
import android.content.ContentValues
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.MediaStore
import dev.uxide.Call
import java.io.File
import java.io.IOException

/** Files the owner can take out of the app, for `Documents` in src/data/native.rs. */
class Documents {
    fun store(call: Call) = answer(call) {
        val file = File(call.activity.filesDir, call.string("path"))
        file.parentFile?.mkdirs()
        // First next to the old one, so that a full disk never leaves half a file.
        val next = File(file.path + ".new")
        next.writeText(call.string("text"))
        if (!next.renameTo(file)) throw IOException("Nie można zapisać ${file.name}")
    }

    fun shareStored(call: Call) {
        val file = File(call.activity.filesDir, call.string("path"))
        if (!file.exists()) return call.reply(false)
        val type = if (file.extension == "csv") "text/csv" else "application/vnd.sqlite3"
        share(call, file.name, type, file.readBytes()) { call.reply(true) }
    }

    fun shareText(call: Call) =
        share(call, call.string("name"), "text/csv", call.string("text").toByteArray()) { call.reply() }

    /**
     * Other apps can only read a file they get an address for. An app made with Uxide
     * cannot have a `FileProvider`, so the file goes to the phone's Downloads, or on
     * Android 8 and 9 to where the owner chooses.
     */
    private fun share(call: Call, name: String, type: String, content: ByteArray, done: () -> Unit) {
        val resolver = call.activity.contentResolver
        fun write(uri: Uri) = resolver.openOutputStream(uri, "wt")!!.use { it.write(content) }
        try {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
                val create = Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).setType(type).putExtra(Intent.EXTRA_TITLE, name)
                return call.open(create) { _, data ->
                    try {
                        data?.data?.let(::write)
                        done()
                    } catch (error: Exception) {
                        call.fail(error.message ?: error.toString())
                    }
                }
            }
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, name)
                put(MediaStore.MediaColumns.MIME_TYPE, type)
            }
            val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                ?: throw IOException("Nie można zapisać pliku w Pobranych")
            write(uri)
            val send = Intent(Intent.ACTION_SEND)
                .setType(type).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            call.activity.startActivity(Intent.createChooser(send, name))
            done()
        } catch (error: Exception) {
            call.fail(error.message ?: error.toString())
        }
    }

    // --- A folder outside the app ---

    fun pickFolder(call: Call) {
        call.open(Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)) { code, data ->
            val uri = data?.data
            if (code != Activity.RESULT_OK || uri == null) return@open call.reply()
            try {
                val access = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                call.activity.contentResolver.takePersistableUriPermission(uri, access)
                call.reply(uri.toString())
            } catch (error: Exception) {
                call.fail(error.message ?: error.toString())
            }
        }
    }

    fun folderName(call: Call) {
        val name = try {
            DocumentsContract.getTreeDocumentId(Uri.parse(call.string("folder")))
        } catch (_: IllegalArgumentException) {
            ""
        }
        call.reply(name.replace("primary:", "Pamięć wewnętrzna/"))
    }

    fun writeToFolder(call: Call) = answer(call) {
        val resolver = call.activity.contentResolver
        val tree = Uri.parse(call.string("folder"))
        val folder = DocumentsContract.getTreeDocumentId(tree)
        val name = call.string("name")
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder)
        val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME)
        val old = resolver.query(children, columns, null, null, null)?.use { cursor ->
            generateSequence { if (cursor.moveToNext()) cursor.getString(0) to cursor.getString(1) else null }
                .firstOrNull { it.second == name }?.first
        }
        val file = if (old != null) DocumentsContract.buildDocumentUriUsingTree(tree, old) else {
            val parent = DocumentsContract.buildDocumentUriUsingTree(tree, folder)
            DocumentsContract.createDocument(resolver, parent, "text/csv", name)
        }
        val stream = file?.let { resolver.openOutputStream(it, "wt") } ?: throw IOException("Nie można zapisać pliku")
        stream.use { it.write(call.string("text").toByteArray()) }
    }

    private fun answer(call: Call, work: () -> Unit) {
        try {
            work()
            call.reply()
        } catch (error: Exception) {
            call.fail(error.message ?: error.toString())
        }
    }
}
