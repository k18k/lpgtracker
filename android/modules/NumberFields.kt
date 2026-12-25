package modules

import android.text.InputType
import android.text.method.NumberKeyListener
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import dev.uxide.Call

/** Makes fields for decimal numbers take a comma, for `NumberFields` in src/data/native.rs. */
class NumberFields {
    /**
     * Android's own number field takes only a dot and silently drops a comma, although
     * the keyboard shows both: "38,5" would become 385. Remove this once Uxide does it:
     * https://github.com/k18k/uxide/issues/5
     */
    fun takeCommas(call: Call) {
        val root = call.activity.window.decorView
        root.viewTreeObserver.addOnGlobalLayoutListener { visit(root) }
        call.reply()
    }

    private fun visit(view: View) {
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) visit(view.getChildAt(index))
        } else if (view is EditText && view.inputType == DECIMAL && view.keyListener !is Decimal) {
            view.keyListener = Decimal()
        }
    }

    private class Decimal : NumberKeyListener() {
        override fun getInputType() = DECIMAL

        override fun getAcceptedChars() = "0123456789,.".toCharArray()
    }

    private companion object {
        const val DECIMAL = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
    }
}
