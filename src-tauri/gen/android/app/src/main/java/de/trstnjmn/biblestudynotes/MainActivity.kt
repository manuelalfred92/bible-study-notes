package de.trstnjmn.biblestudynotes

import android.graphics.Color
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/**
 * Nicht-generierter Einstiegspunkt (add-android-build).
 *
 * Zwei Geräte-Verhalten, die die Tauri-Vorgabe so nicht mitbringt:
 *
 * 1. **Systemleisten als Padding** — `enableEdgeToEdge()` lässt das
 *    Fenster unter Status- und Navigationsleiste laufen, doch die
 *    generierte WebView füllte das ganze Fenster: Inhalte wurden unter
 *    den Leisten gezeichnet (Pixel-4a-Screenshot, Nutzer-Feedback; der
 *    Editor-Zurück-Button verschwand hinter der Statusleiste). Jetzt
 *    bekommt die WebView die Insets der Systemleisten + des Cutouts als
 *    Padding; der freiwerde Streifen zeigt den Fensterhintergrund des
 *    Themes (`themes.xml`, an `--panel` aus `src/app.css` angeglichen).
 *    CSS `env(safe-area-inset-*)` ist bewusst nicht im Spiel: ohne
 *    `viewport-fit=cover` im Viewport-Meta meldet die WebView-Viewport-
 *    Fläche nie Safe-Area-Insets.
 *
 * 2. **Zurück-Taste/Geste navigiert in der App** — die generierte
 *    `TauriActivity` setzt `handleBackNavigation = false`, ein Zurück-
 *    Tritt Beendete daher sofort die Activity. Jetzt fragt jeder Tritt
 *    zuerst das Frontend (`window.__androidBackPressed`, siehe
 *    `src/lib/androidBack.svelte.ts`): Dialoge, Lesefläche, Kompakt-
 *    Editor schließen bzw. zurück in den Notizen-Bereich. Erst wenn
 *    nichts mehr zurückzuholen ist, antwortet das JS mit `"exit"` und
 *    die Activity wird beendet.
 */
class MainActivity : TauriActivity() {
  private var webView: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)

    onBackPressedDispatcher.addCallback(
      this,
      object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
          val view = webView
          if (view == null) {
            // Seite noch nicht geladen: nichts In-App zurückzuholen.
            finish()
            return
          }
          view.evaluateJavascript(BACK_QUERY_JS) { result ->
            // evaluateJavascript liefert das JS-Ergebnis als JSON-
            // String; `"exit"` kommt maskiert an. `null` (z. B. Seiten-
            // laden fehlgeschlagen) beendet ebenfalls, damit Zurück
            // niemals reaktionslos bleibt.
            if (result == null || result == "\"exit\"") {
              runOnUiThread { finish() }
            }
          }
        }
      },
    )
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    // Transparent, damit im Padding-Bereich der Fensterhintergrund des
    // Themes (themes.xml) durchscheint statt WebView-Weiß.
    webView.setBackgroundColor(Color.TRANSPARENT)
    // Systemleisten + Cutout als WebView-Padding: Der Web-Inhalt bleibt
    // in jeder Ausrichtung frei von den Leisten. Der Listener feuert
    // auch bei Rotation oder sich ändernden Leisten neu.
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout(),
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      insets
    }
    ViewCompat.requestApplyInsets(webView)
  }

  companion object {
    /**
     * Synchrone Abfrage an das Frontend. Liefert immer den String
     * `"handled"` oder `"exit"` — das try/catch sorgt dafür, dass der
     * ValueCallback nie leer bleibt. Ist die Kette (noch) nicht
     * registriert (Seite nicht geladen), ist `"exit"` die richtige
     * Antwort.
     */
    private const val BACK_QUERY_JS =
      "(function(){try{if(typeof window.__androidBackPressed!==\"function\")return \"exit\";return window.__androidBackPressed()?\"handled\":\"exit\";}catch(e){return \"exit\";}})()"
  }
}