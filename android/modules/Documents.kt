package modules

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import dev.uxide.Call
import java.io.IOException
import org.json.JSONObject

/** The app's folders and one the owner chooses, for `Documents` in src/data/native.rs. */
class Documents {
    fun places(call: Call) = call.reply(
        JSONObject()
            .put("documents", call.activity.filesDir.path)
            .put("databases", call.activity.getDatabasePath("any").parent),
    )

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
