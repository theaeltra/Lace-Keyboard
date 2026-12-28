package io.github.theaeltra.lace

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.os.Build
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import io.github.theaeltra.lace.KeyboardLayout.Face
import io.github.theaeltra.lace.KeyboardLayout.Key
import kotlin.math.min

/** Draws the keyboard and passes touches on. `design/render.js` is the drawing reference. */
@SuppressLint("ViewConstructor")
internal class KeyboardView(
    context: Context,
    private val layout: KeyboardLayout,
    private val listener: Listener,
) : View(context) {
    interface Listener {
        fun onTouch(phase: Int, pointer: Int, xDp: Float, yDp: Float, timeMs: Long)

        fun onWidthChanged(widthDp: Float)
    }

    private class KeyState(val key: Key) {
        val modifier = when (key.id) {
            "ctrl" -> Protocol.MOD_CTRL
            "alt" -> Protocol.MOD_ALT
            "shift" -> Protocol.MOD_SHIFT
            else -> 0
        }
        val isLetter = key.id.length == 1 && key.id[0] in 'a'..'z'
        val shiftedLabel = if (isLetter) key.base.label?.uppercase() else null
        var pressed = false
        var modifierState = Protocol.STATE_OFF
    }

    private val density = resources.displayMetrics.density
    private val colors = layout.colors
    private val keys = layout.keys.map(::KeyState)
    private var symbols = false
    private var shifted = false
    private var cursorMode = false
    private var widthDp = 0f

    /** Below 1 only on short screens, until landscape has its own layout. */
    private val scaleY = min(
        1f,
        resources.configuration.screenHeightDp * MAX_SCREEN_SHARE / layout.heightDp,
    )

    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val text = Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG).apply {
        textAlign = Paint.Align.CENTER
        typeface = Typeface.SANS_SERIF
    }

    init {
        isHapticFeedbackEnabled = true
        contentDescription = context.getString(R.string.app_name)
    }

    /** Applies an action that only changes how the keyboard looks. */
    fun show(kind: Int, value: Int, extra: Int) {
        when (kind) {
            Protocol.PRESS -> keys[value].pressed = true
            Protocol.RELEASE -> keys[value].pressed = false
            Protocol.LAYER -> symbols = value == Protocol.LAYER_SYMBOLS
            Protocol.CURSOR_MODE -> cursorMode = value != 0
            Protocol.MODIFIER -> {
                for (key in keys) if (key.modifier == value) key.modifierState = extra
                if (value == Protocol.MOD_SHIFT) shifted = extra != Protocol.STATE_OFF
            }
        }
        invalidate()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        requestApplyInsets()
    }

    override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val sides = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            val bottom = insets.getInsets(WindowInsets.Type.navigationBars()).bottom
            setPadding(sides.left, 0, sides.right, bottom)
        } else {
            @Suppress("DEPRECATION")
            setPadding(insets.systemWindowInsetLeft, 0, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
        }
        return insets
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val height = (layout.heightDp * scaleY * density).toInt() + paddingTop + paddingBottom
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), height)
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        val newWidthDp = (right - left - paddingLeft - paddingRight) / density
        if (newWidthDp > 0 && newWidthDp != widthDp) {
            widthDp = newWidthDp
            listener.onWidthChanged(newWidthDp)
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN ->
                send(Protocol.PHASE_DOWN, event, event.actionIndex)

            MotionEvent.ACTION_MOVE -> sendAll(Protocol.PHASE_MOVE, event)

            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                val canceled = event.flags and MotionEvent.FLAG_CANCELED != 0
                send(if (canceled) Protocol.PHASE_CANCEL else Protocol.PHASE_UP, event, event.actionIndex)
            }

            MotionEvent.ACTION_CANCEL -> sendAll(Protocol.PHASE_CANCEL, event)
        }
        return true
    }

    private fun sendAll(phase: Int, event: MotionEvent) {
        for (index in 0 until event.pointerCount) send(phase, event, index)
    }

    private fun send(phase: Int, event: MotionEvent, index: Int) {
        val x = (event.getX(index) - paddingLeft) / density
        val y = (event.getY(index) - paddingTop) / (density * scaleY)
        listener.onTouch(phase, event.getPointerId(index), x, y, event.eventTime)
    }

    override fun onDraw(canvas: Canvas) {
        canvas.drawColor(colors.background)
        canvas.translate(paddingLeft.toFloat(), paddingTop.toFloat())
        canvas.scale(density, density)
        for (key in keys) drawKey(canvas, key)
    }

    private fun drawKey(canvas: Canvas, state: KeyState) {
        val key = state.key
        val unit = widthDp / layout.columns
        val left = key.x * unit + layout.gapX / 2
        val top = key.y * scaleY + layout.gapY / 2
        val width = key.width * unit - layout.gapX
        val height = key.height * scaleY - layout.gapY
        val centerX = left + width / 2
        val centerY = top + height / 2

        val steering = cursorMode && key.trackpad
        val alpha = if (cursorMode && !steering) DIMMED_ALPHA else 255
        val locked = state.modifierState == Protocol.STATE_LOCKED
        val accent = steering || (!state.pressed && (key.style == "accent" || locked))
        val foreground = withAlpha(if (accent) colors.onAccent else colors.label, alpha)
        val hint = withAlpha(colors.hint, alpha)

        fill.color = withAlpha(
            when {
                accent -> colors.accent
                state.pressed -> colors.keyPressed
                key.style == "modifier" -> colors.keyModifier
                else -> colors.key
            },
            alpha,
        )
        val radius = layout.cornerRadius
        canvas.drawRoundRect(left, top, left + width, top + height, radius, radius, fill)
        if (state.modifierState == Protocol.STATE_ONE_SHOT) {
            stroke.color = withAlpha(colors.accent, alpha)
            stroke.strokeWidth = OUTLINE_WIDTH
            val inset = OUTLINE_WIDTH / 2
            canvas.drawRoundRect(
                left + inset, top + inset, left + width - inset, top + height - inset,
                radius - inset, radius - inset, stroke,
            )
        }

        if (steering) {
            for (i in STEERING_ICONS.indices) {
                drawIcon(canvas, STEERING_ICONS[i], centerX + (i - 1.5f) * STEERING_SPACING, centerY, foreground, hint)
            }
            return
        }

        val face = if (symbols && key.symbols != null) key.symbols else key.base
        if (face.icon != null) {
            drawIcon(canvas, face.icon, centerX, centerY, foreground, hint)
        } else {
            drawLabel(canvas, state, face, centerX, centerY, width, height, foreground)
        }
        if (face.flick != null) {
            val length = face.flick.length
            drawText(canvas, face.flick, left + width - 5f - length * 2.8f, top + 9.5f, if (length > 1) 9f else 12f, hint)
        }
        if (key.homing) {
            fill.color = hint
            val markerTop = top + height - 5f
            canvas.drawRoundRect(centerX - 5f, markerTop, centerX + 5f, markerTop + 1.6f, 0.8f, 0.8f, fill)
        }
    }

    private fun drawLabel(
        canvas: Canvas,
        state: KeyState,
        face: Face,
        centerX: Float,
        centerY: Float,
        width: Float,
        height: Float,
        color: Int,
    ) {
        val isBase = face === state.key.base
        val label = (if (isBase && shifted) state.shiftedLabel else null) ?: face.label ?: return
        val size = when {
            label.length == 1 -> if (height > 42f) 22f else 18f
            label.length > 4 -> 8.5f
            label.length == 4 && width < 40f -> 9.5f
            else -> 12.5f
        }
        val offset = if (face.flick != null || (isBase && state.isLetter)) 4f else 0f
        drawText(canvas, label, centerX, centerY + offset, size, color)
    }

    private fun drawText(canvas: Canvas, label: String, x: Float, centerY: Float, size: Float, color: Int) {
        text.color = color
        text.textSize = size
        canvas.drawText(label, x, centerY + size * 0.355f, text)
    }

    private fun drawIcon(canvas: Canvas, name: String, x: Float, y: Float, color: Int, hint: Int) {
        if (name == "space") {
            fill.color = hint
            for (i in -3..3) canvas.drawCircle(x + i * 9f, y, 1.4f, fill)
            return
        }
        val path = ICONS[name] ?: return
        stroke.color = color
        stroke.strokeWidth = if (name == "enter") 2f else 1.8f
        canvas.save()
        canvas.translate(x, y)
        canvas.drawPath(path, stroke)
        canvas.restore()
    }

    private fun withAlpha(color: Int, alpha: Int): Int = (color and 0xFFFFFF) or (alpha shl 24)

    private companion object {
        const val MAX_SCREEN_SHARE = 0.55f
        const val DIMMED_ALPHA = 71
        const val OUTLINE_WIDTH = 2f
        const val STEERING_SPACING = 30f
        val STEERING_ICONS = arrayOf("left", "up", "down", "right")

        /** Each icon is a list of lines, centered on 0,0. */
        val ICONS = mapOf(
            "left" to icon(floatArrayOf(6f, 0f, -6f, 0f), floatArrayOf(-1.5f, -4.5f, -6f, 0f, -1.5f, 4.5f)),
            "right" to icon(floatArrayOf(-6f, 0f, 6f, 0f), floatArrayOf(1.5f, -4.5f, 6f, 0f, 1.5f, 4.5f)),
            "up" to icon(floatArrayOf(0f, 6f, 0f, -6f), floatArrayOf(-4.5f, -1.5f, 0f, -6f, 4.5f, -1.5f)),
            "down" to icon(floatArrayOf(0f, -6f, 0f, 6f), floatArrayOf(-4.5f, 1.5f, 0f, 6f, 4.5f, 1.5f)),
            "enter" to icon(floatArrayOf(9f, -7f, 9f, 2f, -9f, 2f), floatArrayOf(-4f, -3f, -9f, 2f, -4f, 7f)),
            "shift" to icon(
                floatArrayOf(0f, -9f, 9f, 0f, 4.5f, 0f, 4.5f, 7.5f, -4.5f, 7.5f, -4.5f, 0f, -9f, 0f, 0f, -9f),
            ),
            "backspace" to icon(
                floatArrayOf(-11f, 0f, -4f, -7.5f, 10f, -7.5f, 10f, 7.5f, -4f, 7.5f, -11f, 0f),
                floatArrayOf(0f, -3f, 6f, 3f),
                floatArrayOf(6f, -3f, 0f, 3f),
            ),
        )

        fun icon(vararg lines: FloatArray) = Path().apply {
            for (points in lines) {
                moveTo(points[0], points[1])
                for (i in 2 until points.size step 2) lineTo(points[i], points[i + 1])
            }
        }
    }
}
