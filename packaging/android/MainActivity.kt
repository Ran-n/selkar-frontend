/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:15.950448
+ Revised: 	2026/12/24 16:57:32.995668
*/

package dev.dioxus.main

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.annotation.Keep
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.graphics.drawable.IconCompat
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.json.JSONObject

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
        // coming back from the recent apps brings the old intent again
        val isOld = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (savedInstanceState == null && !isOld) tapped = intent.getStringExtra(TAPPED)
        onBackPressedDispatcher.addCallback(this) { moveTaskToBack(true) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.getStringExtra(TAPPED)?.let { tapped = it }
    }

    /** The data of the push that was pressed, until Rust takes it. */
    @Volatile
    private var tapped: String? = null

    /**
     * Keeps what pushes need while the app is closed, and asks Firebase for this phone's token. Rust calls these five by
     * name (crates/platform/notices/src/android.rs).
     */
    @Keep
    fun startPushes(firebase: String, words: String, account: String) {
        val kept = PushMemory(this)
        kept.account = account
        kept.firebase = firebase
        kept.words = words
        if (connect(this)) FirebaseMessaging.getInstance().token.addOnSuccessListener { kept.token = it }
    }

    /** Nobody is signed in: what the last person was told goes, and nothing more is shown. */
    @Keep
    fun stopPushes() {
        PushMemory(this).account = null
        tapped = null
        NotificationManagerCompat.from(this).cancelAll()
    }

    @Keep
    fun pushToken(): String? = PushMemory(this).token

    /** Android itself stops showing the question to someone who keeps refusing. */
    @Keep
    fun askToNotify() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        val permission = Manifest.permission.POST_NOTIFICATIONS
        if (checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED) return
        runOnUiThread { requestPermissions(arrayOf(permission), 0) }
    }

    @Keep
    fun takeTapped(): String? {
        val data = tapped ?: return null
        tapped = null
        return data.takeIf { JSONObject(it).optString("account") == PushMemory(this).account }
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

/** The extra of an intent that holds the data of the push it came from. */
private const val TAPPED = "tapped"

/** What pushes need while the Rust side isn't running. None of it is secret, but the token stays on the phone. */
private class PushMemory(context: Context) {
    private val kept = context.getSharedPreferences("pushes", Context.MODE_PRIVATE)

    /** The Firebase project, as crates/platform/notices/build.rs writes it; empty without one. */
    var firebase: String? by Kept("firebase")

    /** What each kind says, in the person's language. */
    var words: String? by Kept("words")
    var token: String? by Kept("token")

    /** Who is signed in, by number; a push for anyone else isn't shown. */
    var account: String? by Kept("account")

    private inner class Kept(private val name: String) {
        operator fun getValue(owner: Any, property: Any?): String? = kept.getString(name, null)

        operator fun setValue(owner: Any, property: Any?, value: String?) = kept.edit().putString(name, value).apply()
    }
}

/** Starts Firebase with the kept project. `false` in a build without one. */
private fun connect(context: Context): Boolean {
    if (FirebaseApp.getApps(context).isNotEmpty()) return true
    val firebase = PushMemory(context).firebase
    if (firebase.isNullOrEmpty()) return false
    val project = JSONObject(firebase)
    val options = FirebaseOptions.Builder()
        .setProjectId(project.getString("project"))
        .setGcmSenderId(project.getString("sender"))
        .setApplicationId(project.getString("app"))
        .setApiKey(project.getString("key"))
        .build()
    FirebaseApp.initializeApp(context, options)
    return true
}

/** Shows the pushes, also when the app is closed. The server sends what happened, and the words are here. */
class PushService : FirebaseMessagingService() {
    override fun onCreate() {
        super.onCreate()
        connect(this)
    }

    override fun onNewToken(token: String) {
        PushMemory(this).token = token
    }

    override fun onMessageReceived(message: RemoteMessage) {
        val kept = PushMemory(this)
        if (kept.account == null || message.data["account"] != kept.account) return
        val words = JSONObject(kept.words ?: return)
        val said = words.optString(message.data["kind"] ?: "", words.getString("other"))
        val text = said.replace("{0}", message.data["title"] ?: "")
        val id = message.data["notification"]?.hashCode() ?: 0
        val manager = NotificationManagerCompat.from(this)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val name = words.getString("notices")
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_DEFAULT),
            )
        }
        val open = Intent(this, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(TAPPED, JSONObject(message.data as Map<*, *>).toString())
        val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        val shown = NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(IconCompat.createWithBitmap(letter()))
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setContentIntent(PendingIntent.getActivity(this, id, open, flags))
            .setAutoCancel(true)
            .build()
        try {
            manager.notify(id, shown)
        } catch (refused: SecurityException) {
            android.util.Log.i("selkar", "not allowed to notify", refused)
        }
    }

    /** The status bar shows only an icon's shape; dx's project has no place for a drawable. */
    private fun letter(): Bitmap {
        val icon = Bitmap.createBitmap(ICON, ICON, Bitmap.Config.ARGB_8888)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.WHITE
            textSize = ICON.toFloat()
            textAlign = Paint.Align.CENTER
            typeface = Typeface.DEFAULT_BOLD
        }
        val middle = ICON / 2f
        Canvas(icon).drawText("S", middle, middle - (paint.ascent() + paint.descent()) / 2, paint)
        return icon
    }

    private companion object {
        const val CHANNEL = "notices"
        const val ICON = 96
    }
}
