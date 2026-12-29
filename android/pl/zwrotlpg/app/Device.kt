package pl.zwrotlpg.app

import android.animation.ValueAnimator
import android.app.KeyguardManager
import android.hardware.biometrics.BiometricManager.Authenticators
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import dev.uxide.Call

/** See src/ui/device.rs. */
class Device {
    // The dialog takes the code of the phone since Android 10.
    fun knowsOwner(call: Call) = call.reply(
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q &&
            call.activity.getSystemService(KeyguardManager::class.java).isDeviceSecure
    )

    fun unlock(call: Call) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return call.reply(false)
        val dialog = BiometricPrompt.Builder(call.activity).setTitle(call.string("reason"))
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            dialog.setAllowedAuthenticators(Authenticators.BIOMETRIC_WEAK or Authenticators.DEVICE_CREDENTIAL)
        } else {
            @Suppress("DEPRECATION")
            dialog.setDeviceCredentialAllowed(true)
        }
        // A finger that is not known is no answer yet: the owner tries again.
        val answer = object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) = call.reply(true)
            override fun onAuthenticationError(code: Int, message: CharSequence) = call.reply(false)
        }
        dialog.build().authenticate(CancellationSignal(), call.activity.mainExecutor, answer)
    }

    fun lessMotion(call: Call) = call.reply(!ValueAnimator.areAnimatorsEnabled())
}
