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

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.Inet4Address
import java.net.InetSocketAddress
import java.net.NetworkInterface
import java.net.ServerSocket
import java.net.URL
import java.security.SecureRandom
import java.util.Locale
import java.util.UUID

/** The core running on the phone: its configuration, its process and requests to it. */
object Core {
    /** Fixed, so the pages keep their origin, and what they store, across restarts. */
    const val PORT = 8765

    /** Where the core listens: this phone only. */
    const val ORIGIN = "http://127.0.0.1:$PORT"

    private var process: Process? = null

    /** The phone's address while the core shares the match on the network, null otherwise. */
    @Volatile
    var sharedAt: String? = null
        private set

    /** Whether the core's process is running. */
    val alive: Boolean get() = process?.isAlive == true

    /**
     * Start the core unless it runs already, sharing the match at `shareAt` when given; false
     * when something else holds its port or it cannot be run. Its output holds the token, so
     * it goes to a private file, not logcat.
     */
    @Synchronized
    fun start(context: Context, shareAt: String? = null): Boolean {
        if (alive) return true
        if (!portFree()) return false
        val files = context.filesDir
        val program = File(context.applicationInfo.nativeLibraryDir, "libpyball.so")
        process = try {
            ProcessBuilder(program.path, "--config", config(context).path)
                .directory(files)
                .redirectErrorStream(true)
                .redirectOutput(File(files, "pyball.log"))
                .apply {
                    environment()["HOME"] = files.path
                    environment()["TMPDIR"] = context.cacheDir.path
                    // Overrides, so config.toml keeps listening on this phone only.
                    if (shareAt != null) {
                        environment()["PYBALL_CORE_LISTEN_ADDRESS"] = "0.0.0.0"
                        environment()["PYBALL_CORE_MATCH_TOKEN"] = matchToken(context)
                        environment()["PYBALL_CORE_BASE_URL"] = "http://$shareAt:$PORT"
                    }
                }
                .start()
        } catch (_: IOException) {
            null
        }
        sharedAt = shareAt.takeIf { process != null }
        return process != null
    }

    /** Stop the core and wait for it to let go of its port. */
    @Synchronized
    fun stop() {
        process?.run {
            destroy()
            waitFor()
        }
        process = null
        sharedAt = null
    }

    /**
     * The phone's private IPv4 address on its hotspot or Wi-Fi, null when it has neither.
     * Interface names differ between phones, so it asks Android which interfaces carry the
     * networks the phone joined: mobile data and VPNs never count, and a hotspot, which is
     * none of them, comes before the Wi-Fi the phone joined. Interface flags are not read:
     * Android hides them from apps.
     */
    @Suppress("DEPRECATION") // allNetworks: the callbacks that replace it are asynchronous.
    fun address(context: Context): String? {
        val connectivity = context.getSystemService(ConnectivityManager::class.java)
        val joined = connectivity.allNetworks.mapNotNull { network ->
            val name = connectivity.getLinkProperties(network)?.interfaceName
            val capabilities = connectivity.getNetworkCapabilities(network)
            if (name == null || capabilities == null) return@mapNotNull null
            val local = !capabilities.hasTransport(NetworkCapabilities.TRANSPORT_VPN) &&
                (capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) ||
                    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET))
            name to local
        }.toMap()
        return NetworkInterface.getNetworkInterfaces()?.toList().orEmpty()
            .filter { joined[it.name] != false }
            .sortedBy { it.name in joined }
            .flatMap { it.inetAddresses.toList() }
            .firstOrNull { it is Inet4Address && it.isSiteLocalAddress }
            ?.hostAddress
    }

    /** The match token of sharing, made on first use and kept so a tablet's link keeps working. */
    private fun matchToken(context: Context): String {
        val file = File(context.filesDir, "match_token")
        if (!file.exists()) file.writeText(UUID.randomUUID().toString())
        return file.readText()
    }

    /** The manage token written in config.toml on first launch. */
    fun token(context: Context): String =
        Regex("""(?m)^manage_token = "([^"]*)"""")
            .find(config(context).readText())!!.groupValues[1]

    /** A request to `path` of the core, with `cookie` when the pages have one. */
    fun open(path: String, cookie: String? = null): HttpURLConnection =
        (URL(ORIGIN + path).openConnection() as HttpURLConnection).apply {
            if (cookie != null) setRequestProperty("Cookie", cookie)
        }

    private fun portFree(): Boolean = try {
        ServerSocket().use {
            it.reuseAddress = true
            it.bind(InetSocketAddress(InetAddress.getByName("127.0.0.1"), PORT))
        }
        true
    } catch (_: IOException) {
        false
    }

    /** config.toml, written from the shipped template on first launch. */
    private fun config(context: Context): File {
        val file = File(context.filesDir, "config.toml")
        if (file.exists()) return file
        var text = context.assets.open("config.toml").bufferedReader().use { it.readText() }
        val token = ByteArray(32).also(SecureRandom()::nextBytes)
            .joinToString("") { "%02x".format(it) }
        val language = if (Locale.getDefault().language == "es") "es_ES" else "en_US"
        for ((key, value) in listOf(
            "base_url" to "\"$ORIGIN\"",
            "api_port" to "$PORT",
            "listen_address" to "\"127.0.0.1\"",
            "locale" to "\"$language.UTF-8\"",
            "manage_token" to "\"$token\"",
        )) {
            val line = Regex("(?m)^(# )?$key = .*$")
            // A template that lost a key must not leave the server open to the network.
            check(line.containsMatchIn(text)) { "config.toml template has no $key" }
            text = line.replaceFirst(text, "$key = $value")
        }
        val draft = File(context.filesDir, "config.toml.new")
        draft.writeText(text)
        check(draft.renameTo(file)) { "cannot write config.toml" }
        return file
    }
}
