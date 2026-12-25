/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:15.950448
+ Revised: 	2026/12/25 17:58:50.254371
*/

package dev.dioxus.main

import android.Manifest
import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.annotation.Keep
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.core.graphics.drawable.IconCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.json.JSONObject

typealias BuildConfig = com.breren.selkar.BuildConfig

/**
 * The app's only activity: the page fills the whole screen, under the status and navigation bars, and keeps clear of
 * them with the sizes `Bars` gives it. Named in Dioxus.toml, because dx writes the Android project again at every build.
 */
class MainActivity : WryActivity() {
    private val bars = Bars()
    private var page: WebView? = null

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        // the window's own colour shows until the page paints, instead of the web view's white
        webView.setBackgroundColor(Color.TRANSPARENT)
        webView.addJavascriptInterface(bars, "SelkarBars")
        webView.addJavascriptInterface(Files(), "SelkarFiles")
        ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
            val covered = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime(),
            )
            val density = view.resources.displayMetrics.density
            bars.top = covered.top / density
            bars.bottom = covered.bottom / density
            webView.evaluateJavascript("window.dispatchEvent(new Event('selkarbars'))", null)
            WindowInsetsCompat.CONSUMED
        }
    }

    override fun onResume() {
        super.onResume()
        UpdateInstaller.showWaiting(this)
    }

    /**
     * Hands the verified update at `path` to Android's installer; null once it has it, else why not. `allow` means
     * Android wants the person's permission first: its screen for that is open. Rust calls it by name
     * (crates/platform/updater/src/place/android.rs).
     */
    @Keep
    fun installApk(path: String): String? {
        if (!mayInstall()) return "allow"
        return UpdateInstaller(this).install(path)
    }

    /** Whether Android lets this app install one; when it doesn't, its screen for that is open. Rust calls it by name. */
    @Keep
    fun mayInstall(): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O || packageManager.canRequestPackageInstalls()) return true
        val screen = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))
        startActivity(screen.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return false
    }

    /**
     * What came of the update handed over last: null while the person decides, empty once installed, `cancelled` when
     * they declined, else why Android refused it. Rust calls it by name.
     */
    @Keep
    fun installAnswer(): String? = UpdateInstaller.answer

    /** Off, or the web view's own way back would come before the one below. */
    override val handleBackNavigation = false

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }
        super.onCreate(savedInstanceState)
        // coming back from the recent apps brings the old intent again
        val isOld = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (savedInstanceState == null && !isOld) tapped = intent.getStringExtra(TAPPED)
        onBackPressedDispatcher.addCallback(this) { back() }
    }

    /**
     * Back presses the screen's own way back, the element marked `data-back`. Without one the app goes to the
     * background, never to its end: the Rust side can't survive the activity being destroyed.
     */
    private fun back() {
        val press = "(() => { const b = document.querySelector('[data-back]'); b?.click(); return !!b; })()"
        val shown = page ?: return
        shown.evaluateJavascript(press) { pressed -> if (pressed != "true") moveTaskToBack(true) }
    }

    /** What the page can ask of the bars. The page calls it on a thread of the web view's own. */
    inner class Bars {
        @Volatile var top = 0f

        @Volatile var bottom = 0f

        /** The height the status bar covers, in CSS pixels. */
        @JavascriptInterface
        fun top(): Float = top

        /** The height the navigation bar or the keyboard covers, in CSS pixels. */
        @JavascriptInterface
        fun bottom(): Float = bottom

        /** Draws each bar's icons dark, where the page is light, or light. */
        @JavascriptInterface
        fun icons(darkOnTop: Boolean, darkBelow: Boolean) {
            runOnUiThread {
                WindowCompat.getInsetsController(window, window.decorView).apply {
                    isAppearanceLightStatusBars = darkOnTop
                    isAppearanceLightNavigationBars = darkBelow
                }
            }
        }
    }

    /** Files for the person to keep. */
    inner class Files {
        /** Saves `text` as `name` in Downloads; answers where it is, or null when it could not. */
        @JavascriptInterface
        fun save(name: String, text: String): String? = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val about = ContentValues().apply { put(MediaStore.Downloads.DISPLAY_NAME, name) }
                val place = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about)!!
                contentResolver.openOutputStream(place)!!.use { it.write(text.toByteArray()) }
                name
            } else {
                // Android 9 lets an app write only in its own folder without asking
                val file = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)!!.resolve(name)
                file.writeText(text)
                file.path
            }
        }.onFailure { Log.e("selkar.files", "not saved", it) }.getOrNull()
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
        val text = said.replace("{1}", message.data["quantity"] ?: "").replace("{0}", message.data["title"] ?: "")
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

/**
 * Installs an update through a PackageInstaller session, Android's way for an app to update itself. Android asks the
 * person on a screen of its own, which an app may open only while it is in front: one asked for meanwhile waits for
 * `onResume`. A newer update asked for while one still waits replaces it.
 */
class UpdateInstaller(private val activity: Activity) {
    /** Writes the APK at `path` into a session and commits it; null once committed, else why not. */
    fun install(path: String): String? {
        answer = null
        val apk = File(path)
        val installer = activity.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(activity.packageName)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED)
        }
        val sessionId = try {
            installer.createSession(params)
        } catch (e: Exception) { // IOException, or SecurityException where Android refuses the app sessions
            Log.e(TAG, "no install session", e)
            return "could not start the install: ${e.message}"
        }
        val receiver = statusReceiver(sessionId)
        try {
            register(receiver, sessionId)
            installer.openSession(sessionId).use { session ->
                session.openWrite(ENTRY, 0, apk.length()).use { out ->
                    apk.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                session.commit(statusSender(sessionId))
            }
        } catch (e: Exception) {
            unregister(activity.applicationContext, receiver)
            abandon(installer, sessionId)
            Log.e(TAG, "install session not written", e)
            return "could not hand the update to Android: ${e.message}"
        }
        Log.i(TAG, "install session committed: ${apk.length()} bytes")
        return null
    }

    private fun actionFor(sessionId: Int): String = "${activity.packageName}.INSTALL_STATUS.$sessionId"

    /** The receiver for the session's answers: the confirmation screen to open, or the result. */
    private fun statusReceiver(sessionId: Int): BroadcastReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                val confirm = confirmation(intent)
                if (confirm == null) {
                    Log.e(TAG, "install needs confirming but Android gave no screen for it")
                    answer = "Android gave no screen to confirm it"
                } else {
                    show(activity, Waiting(sessionId, this, confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)))
                }
                return
            }
            forget(sessionId)
            unregister(activity.applicationContext, this)
            val message = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE).orEmpty()
            when (status) {
                PackageInstaller.STATUS_SUCCESS -> {
                    Log.i(TAG, "update installed")
                    answer = ""
                }
                PackageInstaller.STATUS_FAILURE_ABORTED -> {
                    Log.i(TAG, "update install cancelled: $message")
                    answer = "cancelled"
                }
                else -> {
                    Log.e(TAG, "update install refused: status $status: $message")
                    answer = message.ifEmpty { "Android refused it ($status)" }
                }
            }
        }
    }

    private fun register(receiver: BroadcastReceiver, sessionId: Int) {
        ContextCompat.registerReceiver(
            activity.applicationContext,
            receiver,
            IntentFilter(actionFor(sessionId)),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    /** Where Android answers the session: the receiver's action, sent through a PendingIntent. */
    private fun statusSender(sessionId: Int): android.content.IntentSender {
        val answer = Intent(actionFor(sessionId)).setPackage(activity.packageName)
        val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(activity, sessionId, answer, flags or PendingIntent.FLAG_UPDATE_CURRENT)
            .intentSender
    }

    private fun confirmation(intent: Intent): Intent? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
            @Suppress("DEPRECATION")
            intent.getParcelableExtra(Intent.EXTRA_INTENT)
        }

    companion object {
        private const val TAG = "selkar.update"
        private const val ENTRY = "update.apk"

        /** What `installAnswer` tells. Written on the main thread and the installing one, read by Rust's. */
        @Volatile var answer: String? = null
            private set

        /** A confirmation asked for while the app wasn't in front, with the session and receiver it belongs to. */
        private class Waiting(val sessionId: Int, val receiver: BroadcastReceiver, val confirm: Intent)

        /** The newest waiting confirmation. Touched only on the main thread: receivers and onResume run there. */
        private var waiting: Waiting? = null

        /** Opens the confirmation now if the app is in front, else when it next is; it replaces a waiting one. */
        private fun show(activity: Activity, next: Waiting) {
            waiting?.let { supersede(activity, it) }
            val inFront = (activity as? LifecycleOwner)?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.RESUMED)
            if (inFront == true) {
                activity.startActivity(next.confirm)
            } else {
                Log.i(TAG, "install confirmation waits for the app to be in front")
                waiting = next
            }
        }

        /** Gives up a waiting confirmation that a newer install replaces: its session abandoned, its receiver freed. */
        private fun supersede(activity: Activity, older: Waiting) {
            Log.i(TAG, "a newer install replaces the one waiting for its confirmation")
            waiting = null
            unregister(activity.applicationContext, older.receiver)
            abandon(activity.packageManager.packageInstaller, older.sessionId)
        }

        /** Drops the waiting confirmation of a session that has ended, if it is the one waiting. */
        private fun forget(sessionId: Int) {
            if (waiting?.sessionId == sessionId) {
                waiting = null
            }
        }

        private fun unregister(context: Context, receiver: BroadcastReceiver) {
            try {
                context.unregisterReceiver(receiver)
            } catch (e: IllegalArgumentException) {
                Log.e(TAG, "install status receiver not released", e)
            }
        }

        private fun abandon(installer: PackageInstaller, sessionId: Int) {
            try {
                installer.abandonSession(sessionId)
            } catch (e: Exception) {
                Log.e(TAG, "install session $sessionId not abandoned", e)
            }
        }

        /** Opens a confirmation that waited for the app to come to the front. */
        fun showWaiting(activity: Activity) {
            val next = waiting ?: return
            waiting = null
            Log.i(TAG, "opening the install confirmation that waited")
            activity.startActivity(next.confirm)
        }
    }
}
