package modules

import dev.uxide.Call
import org.json.JSONObject

/**
 * Keeps what `DrawingView` and `FigureView` show, for `Drawings` in src/data/native.rs.
 * A view receives only a number from Uxide, so it receives the id of its drawing.
 */
class Drawings {
    fun put(call: Call) {
        contents[call.int("id")] = call.arguments.getJSONObject("drawing")
        call.reply()
    }

    fun forget(call: Call) {
        contents.remove(call.int("id"))
        call.reply()
    }

    companion object {
        val contents = HashMap<Int, JSONObject>()
    }
}
