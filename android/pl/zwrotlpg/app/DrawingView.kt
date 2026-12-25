package pl.zwrotlpg.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.ViewConfiguration
import kotlin.math.abs
import kotlin.math.hypot
import org.json.JSONArray
import org.json.JSONObject

/** Draws the marks made in src/ui/drawing.rs. Holding a finger on it shows the values there. */
class DrawingView(context: Context) : Drawn(context) {
    private var stop: Int? = null
    private var x0 = 0f
    private var y0 = 0f
    private val wait = Handler(Looper.getMainLooper())

    override fun changed(before: JSONObject?) {
        stop = null
    }

    private fun across(pair: JSONArray) = (pair.getDouble(0) * width + pair.getDouble(1) * density).toFloat()

    override fun onDraw(canvas: Canvas) {
        val content = content ?: return
        content.getJSONArray("marks").objects().forEach { draw(canvas, it) }
        val stop = stop?.let { content.getJSONArray("stops").optJSONObject(it) } ?: return
        stop.getJSONArray("marks").objects().forEach { draw(canvas, it) }
        drawCard(canvas, stop, content.getJSONObject("card"))
    }

    private fun draw(canvas: Canvas, mark: JSONObject) {
        val points = mark.getJSONArray("points").objects()
            .map { across(it.getJSONArray("x")) to it.getDouble("y").toFloat() * density }
        val (x, y) = points.firstOrNull() ?: return
        val (endX, endY) = points.last()
        val size = mark.getDouble("size").toFloat() * density
        val color = color(mark.getJSONArray("color"))
        paint.color = color
        paint.alpha = (mark.getDouble("opacity") * 255).toInt()
        paint.style = Paint.Style.FILL
        paint.pathEffect = null
        when (val kind = mark.getString("kind")) {
            "line", "area" -> {
                val path = Path().apply {
                    moveTo(x, y)
                    points.drop(1).forEach { lineTo(it.first, it.second) }
                }
                if (kind == "line") {
                    val dashed = mark.getBoolean("dashed")
                    paint.style = Paint.Style.STROKE
                    paint.strokeWidth = size
                    paint.strokeJoin = Paint.Join.ROUND
                    paint.strokeCap = if (dashed) Paint.Cap.BUTT else Paint.Cap.ROUND
                    if (dashed) paint.pathEffect = DashPathEffect(floatArrayOf(4 * density, 4 * density), 0f)
                } else {
                    path.close()
                }
                canvas.drawPath(path, paint)
            }
            "dot" -> canvas.drawCircle(x, y, size, paint)
            "bar" -> {
                val corner = minOf(size, abs(endX - x) / 2, abs(endY - y) / 2)
                canvas.drawRoundRect(
                    minOf(x, endX), minOf(y, endY), maxOf(x, endX), maxOf(y, endY), corner, corner, paint,
                )
            }
            "text" -> {
                val text = mark.getString("text")
                paint.typeface = regular
                paint.textSize = textSize(mark.getDouble("size"), 1.3f)
                val length = paint.measureText(text)
                val left = x + (mark.getInt("side") - 1) / 2f * length
                val middle = y - (paint.ascent() + paint.descent()) / 2
                canvas.text(text, left.coerceIn(0f, maxOf(0f, width - length)), middle, paint.textSize, color, regular)
            }
        }
    }

    private fun drawCard(canvas: Canvas, stop: JSONObject, card: JSONObject) {
        val size = textSize(13.0, 1.3f)
        val line = size * 1.45f
        val rows = stop.getJSONArray("rows").objects()
        fun length(text: String, bold: Boolean): Float {
            paint.textSize = size
            paint.typeface = if (bold) medium else regular
            return paint.measureText(text)
        }
        val title = stop.getString("title")
        val content = rows.maxOfOrNull { length(it.getString("label"), false) + length(it.getString("value"), true) } ?: 0f
        val wide = maxOf(length(title, false), content + 30 * density) + 20 * density
        val high = line * (rows.size + 1) + 14 * density
        val x = (across(stop.getJSONArray("x")) - wide / 2).coerceIn(0f, maxOf(0f, width - wide))
        paint.style = Paint.Style.FILL
        paint.pathEffect = null
        paint.color = color(card.getJSONArray("background"))
        canvas.drawRoundRect(x, 0f, x + wide, high, 8 * density, 8 * density, paint)
        val muted = color(card.getJSONArray("title"))
        val left = x + 10 * density
        var y = 7 * density + size
        canvas.text(title, left, y, size, muted, regular)
        for (row in rows) {
            y += line
            paint.color = color(row.getJSONArray("color"))
            canvas.drawRoundRect(left, y - 8 * density, left + 8 * density, y, 2 * density, 2 * density, paint)
            canvas.text(row.getString("label"), left + 14 * density, y, size, muted, regular)
            val value = row.getString("value")
            val right = x + wide - 10 * density - length(value, true)
            canvas.text(value, right, y, size, color(card.getJSONArray("value")), medium)
        }
    }

    @Suppress("ClickableViewAccessibility") // Its description says what the picture shows.
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val stops = content?.getJSONArray("stops") ?: return false
        if (stops.length() == 0) return false
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                x0 = event.x
                y0 = event.y
                // Short, but long enough to leave scrolling alone.
                wait.postDelayed({
                    parent.requestDisallowInterceptTouchEvent(true)
                    show(x0)
                }, 150)
            }
            MotionEvent.ACTION_MOVE -> when {
                stop != null -> show(event.x)
                hypot(event.x - x0, event.y - y0) > ViewConfiguration.get(context).scaledTouchSlop ->
                    wait.removeCallbacksAndMessages(null)
            }
            else -> {
                wait.removeCallbacksAndMessages(null)
                stop = null
                invalidate()
            }
        }
        return true
    }

    private fun show(x: Float) {
        val stops = content?.getJSONArray("stops")?.objects() ?: return
        val nearest = stops.indices.minByOrNull { abs(across(stops[it].getJSONArray("x")) - x) }
        if (nearest != stop) {
            stop = nearest
            performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK)
            invalidate()
        }
    }
}
