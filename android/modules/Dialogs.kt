package modules

import android.app.AlertDialog
import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.Context
import android.content.DialogInterface
import android.content.res.Configuration
import android.view.ContextThemeWrapper
import dev.uxide.Call
import java.util.Calendar
import java.util.Locale

/** Questions in the system's dialogs, for `Dialogs` in src/data/native.rs. */
class Dialogs {
    /** The names of months and days in Polish, whatever the phone's language is. */
    private fun polish(call: Call): Context {
        val settings = Configuration().apply { setLocale(Locale.forLanguageTag("pl-PL")) }
        return ContextThemeWrapper(call.activity, android.R.style.Theme_DeviceDefault_DayNight).apply {
            applyOverrideConfiguration(settings)
        }
    }

    fun confirm(call: Call) {
        var answer = false
        AlertDialog.Builder(polish(call))
            .setTitle(call.string("title"))
            .setMessage(call.string("message"))
            .setNegativeButton("Anuluj", null)
            .setPositiveButton(call.string("action")) { _, _ -> answer = true }
            .setOnDismissListener { call.reply(answer) }
            .show()
    }

    fun pickMoment(call: Call) {
        val moment = Calendar.getInstance().apply { timeInMillis = call.long("at") }
        var answer: Long? = null
        val dialog = if (call.bool("time")) {
            val set = TimePickerDialog.OnTimeSetListener { _, hour, minute ->
                moment.set(Calendar.HOUR_OF_DAY, hour)
                moment.set(Calendar.MINUTE, minute)
                answer = moment.timeInMillis
            }
            TimePickerDialog(polish(call), set, moment[Calendar.HOUR_OF_DAY], moment[Calendar.MINUTE], true)
        } else {
            val set = DatePickerDialog.OnDateSetListener { _, year, month, day ->
                moment.set(year, month, day)
                answer = moment.timeInMillis
            }
            DatePickerDialog(
                polish(call), set, moment[Calendar.YEAR], moment[Calendar.MONTH], moment[Calendar.DAY_OF_MONTH],
            )
        }
        dialog.setButton(DialogInterface.BUTTON_NEGATIVE, "Anuluj", null as DialogInterface.OnClickListener?)
        dialog.setOnDismissListener { call.reply(answer) }
        dialog.show()
    }
}
