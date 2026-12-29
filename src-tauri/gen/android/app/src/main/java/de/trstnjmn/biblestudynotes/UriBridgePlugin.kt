// URI-Brücke für `content://`-Dateien (Android-Systempicker).
//
// Der Android-Dateipicker (`ACTION_GET_CONTENT` / `ACTION_CREATE_DOCUMENT`)
// liefert URIs statt Dateipfade — `std::fs` kann sie nicht lesen. Diese
// Klasse kopiert eine gewählte Datei über den ContentResolver in den
// app-eigenen Cache (`cacheDir/imports/`) und schreibt eine Cache-Datei
// zurück auf ein `content://`-Ziel (Backup-Export). Originaldateien werden
// niemals angetastet; der Cache wird vom Rust-Kern wieder aufgeräumt.
//
// Die Date-I/O läuft bewusst auf einem Hintergrund-Thread: der Befehl wird
// vom UI-Thread dispatcht (Tauris MainPipe) und würde sonst die UI blockieren.
// `invoke.resolve`/`reject` können von jedem Thread aufgerufen werden.

package de.trstnjmn.biblestudynotes

import android.app.Activity
import android.content.Context
import android.net.Uri
import android.view.inputmethod.InputMethodManager
import android.provider.OpenableColumns
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.util.UUID

@TauriPlugin
class UriBridgePlugin(private val activity: Activity) : Plugin(activity) {
  /** Verzeichnis für Import-Kopien im app-eigenen Cache. */
  private fun importsDir(): File = File(activity.cacheDir, "imports").apply { mkdirs() }

  /** Endung aus dem Anzeigename der URI; Standard `.epub`. Die Endung ist
   * rein optisch — die Parser prüfen den Dateiinhalt, nicht die Endung. */
  private fun extensionFor(uri: Uri): String {
    val name = try {
      activity.contentResolver
        .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
        ?.use { cursor -> if (cursor.moveToFirst()) cursor.getString(0) else null }
    } catch (_: Exception) {
      null
    }
    val ext = name
      ?.substringAfterLast('.', "")
      ?.takeIf { it.length in 1..10 && it.all { ch -> ch.isLetterOrDigit() } }
    return if (ext != null) ".$ext" else ".epub"
  }

  /** Kopiert `uri` in den Cache und liefert `{ path }` zurück. */
  @Command
  fun copyToCache(invoke: Invoke) {
    val uriStr = invoke.getArgs().getString("uri")
    if (uriStr.isBlank()) {
      invoke.reject("Keine Datei übergeben.")
      return
    }
    val context = activity
    Thread {
      try {
        val uri = Uri.parse(uriStr)
        val target = File(importsDir(), UUID.randomUUID().toString() + extensionFor(uri))
        val input = context.contentResolver.openInputStream(uri)
          ?: run {
            invoke.reject("Die ausgewählte Datei konnte nicht gelesen werden.")
            return@Thread
          }
        input.use { source ->
          target.outputStream().use { destination -> source.copyTo(destination) }
        }
        val result = JSObject()
        result.put("path", target.absolutePath)
        invoke.resolve(result)
      } catch (e: Exception) {
        invoke.reject("Die Datei konnte nicht gelesen werden: ${e.message}")
      }
    }.start()
  }

  /** Schreibt die Cache-Datei `srcPath` auf das `content://`-Ziel `uri`. */
  @Command
  fun writeFromCache(invoke: Invoke) {
    val args = invoke.getArgs()
    val srcPath = args.getString("srcPath")
    val targetUri = args.getString("uri")
    if (srcPath.isBlank() || targetUri.isBlank()) {
      invoke.reject("Unvollständige Übergabe an die URI-Brücke.")
      return
    }
    val context = activity
    Thread {
      try {
        val source = File(srcPath)
        if (!source.exists()) {
          invoke.reject("Die Zwischendatei ist nicht mehr vorhanden.")
          return@Thread
        }
        val output = context.contentResolver.openOutputStream(Uri.parse(targetUri), "wt")
          ?: run {
            invoke.reject("Der Zielort konnte nicht geöffnet werden.")
            return@Thread
          }
        output.use { destination ->
          source.inputStream().use { input -> input.copyTo(destination) }
        }
        invoke.resolve()
      } catch (e: Exception) {
        invoke.reject("Die Datei konnte nicht geschrieben werden: ${e.message}")
      }
    }.start()
  }

  /** Schließt die Soft-Tastatur, wenn ein Bibelstellen-Popup aufgeht (#21). */
  @Command
  fun hideKeyboard(invoke: Invoke) {
    activity.runOnUiThread {
      val imm = activity.getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
      val token = activity.currentFocus?.windowToken
      if (imm != null && token != null) {
        imm.hideSoftInputFromWindow(token, 0)
      }
      invoke.resolve()
    }
  }
}