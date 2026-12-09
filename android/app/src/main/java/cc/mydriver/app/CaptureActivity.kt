package cc.mydriver.app

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.view.Gravity
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import java.io.File
import java.util.UUID

/**
 * The in-app camera for the driver's document, selfie and receipt photos (DR-02, DR-16): the camera only, no gallery. The photo is
 * kept in the app's private `captures` folder; the result names the file and its size.
 */
class CaptureActivity : FragmentActivity() {
    private lateinit var preview: PreviewView
    private var capture: ImageCapture? = null

    private val permission = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) startCamera() else cancel()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val front = intent.getBooleanExtra(EXTRA_FRONT, false)
        val root = FrameLayout(this)
        preview = PreviewView(this)
        root.addView(preview, ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        intent.getStringExtra(EXTRA_GUIDE)?.takeIf { it.isNotBlank() }?.let { guide ->
            root.addView(TextView(this).apply {
                text = guide.take(120)
                textSize = 20f
                setTextColor(android.graphics.Color.WHITE)
                setBackgroundColor(0x99000000.toInt())
                gravity = Gravity.CENTER
                setPadding(Ui.dp(context, 12), Ui.dp(context, 12), Ui.dp(context, 12), Ui.dp(context, 12))
            }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP))
        }
        val bottom = Ui.column(this).apply { setPadding(Ui.dp(context, 24), 0, Ui.dp(context, 24), Ui.dp(context, 32)) }
        bottom.addView(Ui.primary(this, getString(R.string.photo_shutter)) { take(front) })
        bottom.addView(Ui.secondary(this, getString(R.string.photo_cancel)) { cancel() })
        root.addView(bottom, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        setContentView(root)
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) startCamera() else permission.launch(Manifest.permission.CAMERA)
    }

    private fun cancel() {
        setResult(RESULT_CANCELED)
        finish()
    }

    private fun startCamera() {
        val front = intent.getBooleanExtra(EXTRA_FRONT, false)
        val future = ProcessCameraProvider.getInstance(this)
        future.addListener({
            val provider = future.get()
            val view = Preview.Builder().build().also { it.setSurfaceProvider(preview.surfaceProvider) }
            val still = ImageCapture.Builder().setCaptureMode(ImageCapture.CAPTURE_MODE_MINIMIZE_LATENCY).build()
            capture = still
            provider.unbindAll()
            provider.bindToLifecycle(this, if (front) CameraSelector.DEFAULT_FRONT_CAMERA else CameraSelector.DEFAULT_BACK_CAMERA, view, still)
        }, ContextCompat.getMainExecutor(this))
    }

    private fun take(@Suppress("UNUSED_PARAMETER") front: Boolean) {
        val still = capture ?: return
        val dir = File(filesDir, "captures").apply { mkdirs() }
        val file = File(dir, "${UUID.randomUUID()}.jpg")
        still.takePicture(ImageCapture.OutputFileOptions.Builder(file).build(), ContextCompat.getMainExecutor(this), object : ImageCapture.OnImageSavedCallback {
            override fun onImageSaved(r: ImageCapture.OutputFileResults) {
                setResult(RESULT_OK, Intent().putExtra(EXTRA_FILE, file.name).putExtra(EXTRA_BYTES, file.length()))
                finish()
            }

            override fun onError(e: ImageCaptureException) {
                cancel()
            }
        })
    }

    companion object {
        const val EXTRA_FRONT = "front"
        const val EXTRA_GUIDE = "guide"
        const val EXTRA_FILE = "file"
        const val EXTRA_BYTES = "bytes"
    }
}
