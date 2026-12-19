// Copyright (c) 2026 Luis Liñán
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

package io.github.lulivi.pyball

import android.Manifest
import android.annotation.SuppressLint
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.URLUtil
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import java.io.File
import java.io.IOException
import kotlin.concurrent.thread

/** `/manage` in a WebView, with what a browser does and a WebView leaves to its app. */
class MainActivity : ComponentActivity() {
    private lateinit var web: WebView

    /** Pulling down reloads the page, as in a browser. */
    private lateinit var refresh: SwipeRefreshLayout

    /** The path being saved while the "Save as" dialog is open. */
    private var saving: String? = null

    /** Waiting for the file of an `<input type="file">`. */
    private var picking: ValueCallback<Array<Uri>>? = null

    private val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() = web.goBack()
    }

    private val notifications =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

    /** Android 17 and later drop what the shared match's devices send without it. */
    private val localNetwork =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
            if (granted) return@registerForActivityResult share(true)
            Toast.makeText(this, R.string.no_local_network, Toast.LENGTH_LONG).show()
            web.reload()
        }

    private val pick = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        picking?.onReceiveValue(uri?.let { arrayOf(it) })
        picking = null
    }

    private val save = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        val path = saving
        val target = it.data?.data
        saving = null
        if (path != null && target != null) {
            fetch(path, { contentResolver.openOutputStream(target)!! }) {
                Toast.makeText(this, R.string.saved, Toast.LENGTH_SHORT).show()
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        web = WebView(this)
        web.settings.javaScriptEnabled = true
        web.settings.domStorageEnabled = true
        web.addJavascriptInterface(Bridge(), "PyBallApp")
        web.webViewClient = Client()
        // Without a WebChromeClient, the import's file picker never opens.
        web.webChromeClient = Chooser()
        web.setDownloadListener { url, _, disposition, type, _ ->
            val uri = Uri.parse(url)
            saving = uri.encodedPath
            save.launch(
                Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType(type)
                    .putExtra(Intent.EXTRA_TITLE, URLUtil.guessFileName(url, disposition, type)),
            )
        }
        refresh = SwipeRefreshLayout(this)
        // With the default wrap_content, a WebView tells the page its height is 0 (`vh`).
        refresh.addView(web, MATCH_PARENT, MATCH_PARENT)
        refresh.setOnRefreshListener { web.reload() }
        // Only /manage turns it on.
        refresh.isEnabled = false
        setContentView(refresh)
        // Keep the page clear of the system bars and the keyboard.
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime(),
            )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        onBackPressedDispatcher.addCallback(this, back)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
        openManage()
    }

    override fun onResume() {
        super.onResume()
        followAddress()
    }

    /** Start the core, sharing the match at `shareAt` when given, and once it answers load `/manage`. */
    private fun openManage(shareAt: String? = null) {
        if (!Core.start(this, shareAt)) return showFailure()
        ContextCompat.startForegroundService(this, Intent(this, CoreService::class.java))
        val token = Core.token(this)
        thread {
            val deadline = System.currentTimeMillis() + 15_000
            while (Core.alive && System.currentTimeMillis() < deadline) {
                try {
                    if (Core.open("/").responseCode == 200) {
                        runOnUiThread {
                            restarting = false
                            web.loadUrl("${Core.ORIGIN}/manage?token=$token")
                        }
                        return@thread
                    }
                } catch (_: IOException) {
                    Thread.sleep(100)
                }
            }
            runOnUiThread { showFailure() }
        }
    }

    /** Whether the core is being restarted, so another restart waits for it to answer. */
    private var restarting = false

    /** Restart the core sharing the match at `shareAt`, or on this phone only when null. */
    private fun restart(shareAt: String?) {
        if (restarting) return
        restarting = true
        thread {
            Core.stop()
            runOnUiThread { openManage(shareAt) }
        }
    }

    /**
     * Turn match sharing on or off; on, only with the local network permission and an address
     * on the hotspot or Wi-Fi.
     */
    private fun share(on: Boolean) {
        if (on && Build.VERSION.SDK_INT >= 37 &&
            checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) != PackageManager.PERMISSION_GRANTED
        ) {
            return localNetwork.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
        }
        val address = if (on) Core.address(this) else null
        if (on && address == null) {
            Toast.makeText(this, R.string.no_address, Toast.LENGTH_LONG).show()
            web.reload()
            return
        }
        restart(address)
    }

    /** While sharing, restart the core on the phone's new address, or stop sharing if it has none. */
    private fun followAddress() {
        val shared = Core.sharedAt ?: return
        val address = Core.address(this)
        if (address == shared) return
        if (address == null) Toast.makeText(this, R.string.no_address, Toast.LENGTH_LONG).show()
        restart(address)
    }

    private fun showFailure() {
        restarting = false
        web.loadData(Uri.encode(getString(R.string.start_failed)), "text/plain; charset=utf-8", null)
    }

    /** Copy `path` of the core into what `output` opens, then run `done` on the UI thread. */
    private fun fetch(path: String, output: () -> java.io.OutputStream, done: () -> Unit) {
        val cookie = CookieManager.getInstance().getCookie(Core.ORIGIN)
        thread {
            try {
                Core.open(path, cookie).inputStream.use { input -> output().use { input.copyTo(it) } }
                runOnUiThread(done)
            } catch (_: IOException) {
                runOnUiThread { Toast.makeText(this, R.string.file_failed, Toast.LENGTH_LONG).show() }
            }
        }
    }

    /**
     * Keeps the core's pages in the app, on 127.0.0.1 even when a link names the address the
     * match is shared at, so they keep one origin; hands any other origin to the browser.
     */
    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val url = request.url
            if ("${url.scheme}://${url.encodedAuthority}" == Core.ORIGIN) return false
            if (Core.sharedAt != null && url.host == Core.sharedAt && url.port == Core.PORT) {
                view.loadUrl(Core.ORIGIN + url.encodedPath + (url.encodedQuery?.let { "?$it" } ?: ""))
                return true
            }
            try {
                startActivity(Intent(Intent.ACTION_VIEW, url))
            } catch (_: ActivityNotFoundException) {
                // Nothing on the phone opens it.
            }
            return true
        }

        override fun doUpdateVisitedHistory(view: WebView, url: String?, isReload: Boolean) {
            back.isEnabled = view.canGoBack()
            // Not on /match, where a stray pull would reload in the middle of a match.
            refresh.isEnabled = url?.let { Uri.parse(it).path } == "/manage"
        }

        override fun onPageFinished(view: WebView, url: String?) {
            refresh.isRefreshing = false
        }
    }

    /** The file picker behind the import of `/manage`. */
    private inner class Chooser : WebChromeClient() {
        override fun onShowFileChooser(
            view: WebView,
            callback: ValueCallback<Array<Uri>>,
            params: FileChooserParams,
        ): Boolean {
            picking?.onReceiveValue(null)
            picking = callback
            // File providers disagree on what a zip is.
            pick.launch(
                arrayOf("application/zip", "application/x-zip-compressed", "application/octet-stream"),
            )
            return true
        }
    }

    /** `window.PyBallApp`, what the pages ask of the app. */
    private inner class Bridge {
        /** Whether the match is shared on the network, after following a change of address. */
        @JavascriptInterface
        fun sharing(): Boolean {
            runOnUiThread { followAddress() }
            return Core.sharedAt != null
        }

        /** Turn match sharing on or off; `/manage` loads again once the core answers. */
        @JavascriptInterface
        fun setSharing(on: Boolean) = runOnUiThread { share(on) }

        /** Offer the image at `path` of the core, with `text`, to the phone's share sheet. */
        @JavascriptInterface
        fun share(path: String, text: String) {
            if (!path.startsWith("/")) return
            val image = File(File(cacheDir, "share").apply { mkdirs() }, "stats.png")
            runOnUiThread {
                fetch(path, { image.outputStream() }) {
                    val uri = FileProvider.getUriForFile(this@MainActivity, "$packageName.files", image)
                    val send = Intent(Intent.ACTION_SEND)
                        .setType("image/png")
                        .putExtra(Intent.EXTRA_STREAM, uri)
                        .putExtra(Intent.EXTRA_TEXT, text)
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    send.clipData = android.content.ClipData.newRawUri(null, uri)
                    startActivity(Intent.createChooser(send, null))
                }
            }
        }
    }
}
