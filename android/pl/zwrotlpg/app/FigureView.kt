package pl.zwrotlpg.app

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.os.SystemClock
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.pow
import org.json.JSONObject

/**
 * A number whose digits roll to a new value one by one, like the prices on a
 * station's sign. With animations turned off they change at once.
 */
class FigureView(context: Context) : Drawn(context) {
    /** Where each digit was, counted from the right, when the last change began. */
    private var before = listOf<Float>()
    private var started = 0L

    override fun changed(before: JSONObject?) {
        val old = before?.getString("text")
        if (old == content?.getString("text")) return
        this.before = if (old == null) emptyList() else digits(old)
        started = SystemClock.uptimeMillis()
    }

    /** Where each character is now, from the right; a digit between two values is a fraction. */
    private fun digits(text: String): List<Float> = text.reversed().mapIndexed { index, character ->
        if (!character.isDigit()) return@mapIndexed 0f
        val passed = (SystemClock.uptimeMillis() - started - index * DELAY) / ROLL
        val done = passed >= 1 || !ValueAnimator.areAnimatorsEnabled()
        val progress = if (done) 1f else 1 - 2f.pow(-10 * maxOf(0f, passed))
        val from = before.getOrElse(index) { 0f }
        from + (character.digitToInt() - from) * progress
    }

    override fun onDraw(canvas: Canvas) {
        val figure = content ?: return
        val text = figure.getString("text")
        val unit = figure.getString("unit")
        val size = textSize(figure.getDouble("size"), 1.25f)
        val color = color(figure.getJSONArray("color"))
        paint.typeface = figures
        paint.textSize = size
        val cell = ('0'..'9').maxOf { paint.measureText(it.toString()) }
        fun advance(character: Char) = if (character.isDigit()) cell else paint.measureText(character.toString())
        val ascent = -paint.ascent()
        val high = ascent + paint.descent()
        val number = text.map(::advance).sum()
        paint.textSize = size * UNIT
        val gap = if (unit.isEmpty()) 0f else 8 * density
        val wide = number + gap + paint.measureText(unit)
        // A long number is drawn smaller instead of being cut.
        val scale = minOf(1f, width / maxOf(wide, 1f), height / maxOf(high, 1f))
        canvas.translate(0f, (height - high * scale) / 2)
        canvas.scale(scale, scale)

        val positions = digits(text).reversed()
        var x = 0f
        for ((index, character) in text.withIndex()) {
            paint.textSize = size
            val room = advance(character)
            if (character.isDigit()) {
                val position = positions[index]
                canvas.save()
                canvas.clipRect(x, 0f, x + room, high)
                for (digit in floor(position).toInt()..ceil(position).toInt()) {
                    val glyph = digit.toString()
                    val left = x + (room - paint.measureText(glyph)) / 2
                    canvas.text(glyph, left, ascent + (digit - position) * high, size, color, figures)
                }
                canvas.restore()
            } else {
                canvas.text(character.toString(), x, ascent, size, color, figures)
            }
            x += room
        }
        canvas.text(unit, x + gap, ascent, size * UNIT, color(figure.getJSONArray("unitColor")), figures)
        if (SystemClock.uptimeMillis() - started < ROLL + DELAY * text.length) postInvalidateOnAnimation()
    }

    private companion object {
        const val ROLL = 560f
        const val DELAY = 45L
        /** The size of the unit, compared to the number. */
        const val UNIT = 0.47f
    }
}
