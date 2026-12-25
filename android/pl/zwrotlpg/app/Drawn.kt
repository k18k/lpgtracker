package pl.zwrotlpg.app

import android.content.Context
import android.content.res.Configuration
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.util.TypedValue
import android.view.View
import modules.Drawings
import org.json.JSONArray
import org.json.JSONObject

/** What the two views have in common: the drawing by its id, sizes, colors and fonts. */
abstract class Drawn(context: Context) : View(context) {
    protected var content: JSONObject? = null
    protected val density: Float get() = resources.displayMetrics.density
    protected val paint = Paint(Paint.ANTI_ALIAS_FLAG)

    fun setValue(value: Double) {
        val next = Drawings.contents[value.toInt()] ?: return
        val before = content
        content = next
        contentDescription = next.getString("label")
        changed(before)
        invalidate()
    }

    protected open fun changed(before: JSONObject?) {}

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        invalidate()
    }

    /** Colors come as a light and a dark value; `mode` says which, unless the phone decides. */
    protected fun color(pair: JSONArray): Int {
        val night = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        val dark = when (content?.optString("mode")) {
            "light" -> false
            "dark" -> true
            else -> night == Configuration.UI_MODE_NIGHT_YES
        }
        return (0xFF000000 or pair.getLong(if (dark) 1 else 0)).toInt()
    }

    /** A text size in pixels that follows the owner's font size, up to `limit` times. */
    protected fun textSize(size: Double, limit: Float): Float {
        val scaled = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, size.toFloat(), resources.displayMetrics)
        return minOf(scaled, size.toFloat() * density * limit)
    }

    protected fun Canvas.text(string: String, x: Float, y: Float, size: Float, color: Int, font: Typeface): Float {
        paint.style = Paint.Style.FILL
        paint.pathEffect = null
        paint.color = color
        paint.textSize = size
        paint.typeface = font
        drawText(string, x, y, paint)
        return paint.measureText(string)
    }

    protected val regular: Typeface by lazy { font("Barlow", "400") }
    protected val medium: Typeface by lazy { font("Barlow", "500") }
    protected val figures: Typeface by lazy { font("Barlow Condensed", "700") }

    /** A font from uxide.toml, by the list that Uxide puts next to the files. */
    private fun font(family: String, weight: String): Typeface = try {
        val lines = context.assets.open("fonts/index.tsv").bufferedReader().readLines().map { it.split("\t") }
        val file = lines.first { it[0] == family && it[1] == weight }[2]
        Typeface.createFromAsset(context.assets, "fonts/$file")
    } catch (_: Exception) {
        Typeface.DEFAULT
    }
}

fun JSONArray.objects(): List<JSONObject> = List(length()) { getJSONObject(it) }
