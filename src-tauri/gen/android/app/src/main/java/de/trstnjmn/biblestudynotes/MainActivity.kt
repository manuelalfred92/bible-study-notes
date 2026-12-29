package de.trstnjmn.biblestudynotes

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsAnimationCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

/**
 * Nicht-generierter Einstiegspunkt (add-android-build).
 *
 * Drei Geräte-Verhalten, die die Tauri-Vorgabe so nicht mitbringt:
 *
 * 1. **Immersive Systemleisten** — Nutzer-Wunsch (Dez 2026): Die App
 *    nutzt den ganzen Bildschirm. Status- und Navigationsleiste sind
 *    standardmäßig ausgeblendet und tauchen nur beim Wischen über den
 *    Rand kurz auf (transient), danach verbergen sie sich wieder.
 *    Zuvor liefen die Leisten als halbtransparente Streifen über die
 *    App-Inhalte (Überlappungs-Bug, Pixel-4a-Screenshot); mit Immersion
 *    ist der Inhalt dauerhaft frei von ihnen. Die Icons der nur
 *    eingeblendeten Leisten werden passend zum System-Theme gefärbt.
 *    Ein Padding-Ansatz (Insets als WebView-Padding) ist bewusst
 *    verworfen: Die WebView ignoriert `setPadding` für ihren Web-Inhalt,
 *    der Streifen wäre nie eingezogen worden.
 *
 * 2. **Zurück-Taste/Geste navigiert in der App** — die generierte
 *    `TauriActivity` setzt `handleBackNavigation = false`, ein Zurück-
 *    Tritt Beendete daher sofort die Activity. Jetzt fragt jeder Tritt
 *    zuerst das Frontend (`window.__androidBackPressed`, siehe
 *    `src/lib/androidBack.svelte.ts`): Dialoge, Lesefläche, Kompakt-
 *    Editor schließen bzw. zurück in den Notizen-Bereich. Erst wenn
 *    nichts mehr zurückzuholen ist, antwortet das JS mit `"exit"` und
 *    die Activity wird beendet.
 *
 * 3. **Tastatur schrumpft die App** — ab Android 15 (targetSdk 35+)
 *    erzwingt Edge-to-Edge, dass `adjustResize` das Fenster nicht mehr
 *    verkleinert; die Tastatur kommt nur als IME-Inset an und würde
 *    den Editor-Unterbau (Werkzeugleiste, Eingabezeile) verdecken. Die
 *    WebView ist das Content-View der Activity (wry:
 *    `setContentView(webView)`); ein unterer Margin zieht sie über die
 *    Tastatur hinaus, der Web-Inhalt läuft um (Viewport schrumpft, das
 *    App-Grid nutzt `height: 100 %`). Padding geht wie unter 1. nicht.
 */
class MainActivity : TauriActivity() {
  private var webView: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    applyImmersive()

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

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    // Nach Berechtigungs-Dialogen oder System-Ereignissen die Leisten
    // wieder verbergen, damit die Immersion erhalten bleibt.
    if (hasFocus) applyImmersive()
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    // Transparent, damit beim Start nicht weiß aufblitzt; sichtbar wird
    // der Fensterhintergrund des Themes nur in der Ladephase, da die
    // Immersion den ganzen Bildschirm nutzt.
    webView.setBackgroundColor(Color.TRANSPARENT)
    applyImeResize(webView)
  }

  /**
   * Hält die WebView über der Tastatur (Klassenkommentar, Punkt 3).
   *
   * Der IME-Inset-Listener setzt den unteren Margin der WebView auf
   * die Tastaturhöhe — beim Zuschlagen der Tastatur auf 0 zurück. Der
   * Animations-Callback begleitet die Tastatur-Animation, damit nicht
   * einmal gesprungen, sondern mitgezogen wird (`DISPATCH_MODE_STOP`:
   * die WebView ist ein Blatt, die Insets müssen nicht weiter).
   */
  private fun applyImeResize(webView: WebView) {
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
      applyImeBottomMargin(view, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
      insets
    }
    ViewCompat.setWindowInsetsAnimationCallback(
      webView,
      object :
        WindowInsetsAnimationCompat.Callback(
          WindowInsetsAnimationCompat.Callback.DISPATCH_MODE_STOP,
        )
      {
        override fun onProgress(
          insets: WindowInsetsCompat,
          runningAnimations: List<WindowInsetsAnimationCompat>,
        ): WindowInsetsCompat {
          applyImeBottomMargin(webView, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
          return insets
        }
      },
    )
  }

  /** Unteren Margin der WebView setzen; Layout-Params sind die der
   *  ContentFrameLayouts (`FrameLayout.LayoutParams`, erbt von
   *  `MarginLayoutParams`). */
  private fun applyImeBottomMargin(view: View, imeBottomPx: Int) {
    val params = view.layoutParams as? ViewGroup.MarginLayoutParams ?: return
    if (params.bottomMargin == imeBottomPx) return
    params.bottomMargin = imeBottomPx
    view.layoutParams = params
  }

  /** Blendet Status- und Navigationsleiste aus; Wischen holt sie transient zurück. */
  private fun applyImmersive() {
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    val nightMode =
      (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
        Configuration.UI_MODE_NIGHT_YES
    // Icons der (nur eingeblendeten) Leisten passend zum Theme färben:
    // dunkle Icons auf hellem, helle auf dunklem Grund.
    controller.isAppearanceLightStatusBars = !nightMode
    controller.isAppearanceLightNavigationBars = !nightMode
    controller.systemBarsBehavior =
      WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    controller.hide(WindowInsetsCompat.Type.systemBars())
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