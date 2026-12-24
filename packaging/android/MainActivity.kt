/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:15.950448
+ Revised: 	2026/12/24 12:22:15.950448
*/

package dev.dioxus.main

import android.graphics.Color
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.addCallback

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
}
