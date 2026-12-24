/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:15.950448
+ Revised: 	2026/12/24 12:22:15.950448
*/

package dev.dioxus.main

import android.content.Context
import android.graphics.Color
import android.os.Bundle
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.annotation.Keep
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

typealias BuildConfig = com.breren.selkar.BuildConfig

/** The app's only activity. Named in Dioxus.toml, because dx writes the Android project again at every build. */
class MainActivity : WryActivity() {
    override fun onWebViewCreate(webView: WebView) {
        // the window's own colour shows until the page paints, instead of the web view's white
        webView.setBackgroundColor(Color.TRANSPARENT)
    }

    /** Off, or the web view's own way back would come before the one below. */
    override val handleBackNavigation = false

    /** Back sends the app to the background, never to its end: the Rust side can't survive the activity's end. */
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this) { moveTaskToBack(true) }
    }

    /** The sign-in token, or null. Rust calls these three by name (crates/platform/credentials/src/android.rs). */
    @Keep
    fun readToken(): String? = Vault(this).read()

    @Keep
    fun writeToken(token: String) = Vault(this).write(token)

    @Keep
    fun forgetToken() = Vault(this).forget()
}

/** One secret, encrypted with a key that never leaves the Android Keystore. */
private class Vault(context: Context) {
    private val kept = context.getSharedPreferences("vault", Context.MODE_PRIVATE)

    fun read(): String? {
        val sealed = kept.getString(ENTRY, null) ?: return null
        val bytes = Base64.decode(sealed, Base64.NO_WRAP)
        val cipher = Cipher.getInstance(CIPHER)
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, bytes, 0, NONCE_BYTES))
        return String(cipher.doFinal(bytes, NONCE_BYTES, bytes.size - NONCE_BYTES))
    }

    fun write(secret: String) {
        val cipher = Cipher.getInstance(CIPHER)
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val sealed = cipher.iv + cipher.doFinal(secret.toByteArray())
        check(kept.edit().putString(ENTRY, Base64.encodeToString(sealed, Base64.NO_WRAP)).commit()) { "not saved" }
    }

    fun forget() {
        check(kept.edit().remove(ENTRY).commit()) { "not removed" }
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(STORE).apply { load(null) }
        (store.getKey(KEY, null) as? SecretKey)?.let { return it }
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        val spec = KeyGenParameterSpec.Builder(KEY, purposes)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE).apply { init(spec) }.generateKey()
    }

    private companion object {
        const val STORE = "AndroidKeyStore"
        const val CIPHER = "AES/GCM/NoPadding"
        const val KEY = "selkar-token"
        const val ENTRY = "token"
        const val NONCE_BYTES = 12
        const val TAG_BITS = 128
    }
}
