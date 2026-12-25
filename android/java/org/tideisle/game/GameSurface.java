package org.tideisle.game;

import android.content.Context;
import android.graphics.PointF;
import android.text.InputType;
import android.util.SparseArray;
import android.util.SparseBooleanArray;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import quad_native.QuadNative;

/** Surface 和触点都用实际像素。pointer index 可随时重排，跨帧仅保留稳定 ID。 */
final class GameSurface extends SurfaceView implements SurfaceHolder.Callback {
    private static final int MOVE = 0, UP = 1, DOWN = 2, CANCEL = 3;
    private final SparseArray<PointF> fingers = new SparseArray<>();
    private final SparseBooleanArray keys = new SparseBooleanArray();
    private final GameController controller;
    private boolean linked = true;
    private boolean surfaceReady;
    private GameInput input;

    GameSurface(Context context) {
        super(context);
        controller = new GameController(context);
        setFocusable(true);
        setFocusableInTouchMode(true);
        getHolder().addCallback(this);
    }
    @Override public void surfaceCreated(SurfaceHolder holder) {
        surfaceReady = true;
        QuadNative.surfaceOnSurfaceCreated(holder.getSurface());
    }
    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        if (w > 0 && h > 0) QuadNative.surfaceOnSurfaceChanged(holder.getSurface(), w, h);
    }
    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        cancelInput();
        if (surfaceReady) QuadNative.surfaceOnSurfaceDestroyed(holder.getSurface());
        surfaceReady = false;
    }
    void detachNative() {
        controller.detach();
        getHolder().removeCallback(this);
        surfaceDestroyed(getHolder());
        linked = false;
        input = null;
    }
    private void cancelFingers() {
        for (int i = 0; i < fingers.size(); ++i) {
            PointF p = fingers.valueAt(i);
            QuadNative.surfaceOnTouch(fingers.keyAt(i), CANCEL, p.x, p.y);
        }
        fingers.clear();
    }
    void cancelInput() {
        controller.clear();
        cancelFingers();
        for (int i = 0; i < keys.size(); ++i) QuadNative.surfaceOnKeyUp(keys.keyAt(i));
        keys.clear();
    }
    private void send(MotionEvent e, int i, int phase) {
        int id = e.getPointerId(i);
        PointF p = fingers.get(id);
        if (phase == DOWN) {
            p = new PointF();
            fingers.put(id, p);
        }
        if (p == null) return; // 失焦取消后，系统可能继续派发旧指针的 UP。
        p.set(e.getX(i), e.getY(i));
        QuadNative.surfaceOnTouch(id, phase, p.x, p.y);
        if (phase == UP || phase == CANCEL) fingers.remove(id);
    }
    @Override public boolean onTouchEvent(MotionEvent e) {
        if (!linked) return false;
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                cancelFingers();
                send(e, e.getActionIndex(), DOWN);
                break;
            case MotionEvent.ACTION_POINTER_DOWN:
                send(e, e.getActionIndex(), DOWN);
                break;
            case MotionEvent.ACTION_MOVE:
                for (int i = 0; i < e.getPointerCount(); ++i) send(e, i, MOVE);
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                send(e, e.getActionIndex(), (e.getFlags() & MotionEvent.FLAG_CANCELED) != 0 ? CANCEL : UP);
                break;
            case MotionEvent.ACTION_CANCEL:
                cancelFingers();
                break;
        }
        return true;
    }
    void tap(int key) {
        if (!linked) return;
        QuadNative.surfaceOnKeyDown(key);
        QuadNative.surfaceOnKeyUp(key);
    }
    @Override public boolean onGenericMotionEvent(MotionEvent event) {
        return (linked && controller.motion(event)) || super.onGenericMotionEvent(event);
    }
    @Override public boolean onKeyDown(int code, KeyEvent event) {
        if (linked && controller.key(code, event, true)) return true;
        if (!linked || event.isSystem() || code == KeyEvent.KEYCODE_BACK) return super.onKeyDown(code, event);
        keys.put(code, true);
        QuadNative.surfaceOnKeyDown(code);
        int cp = event.getUnicodeChar();
        if (cp > 0 && !Character.isISOControl(cp) && !event.isCtrlPressed()) QuadNative.surfaceOnCharacter(cp);
        return true;
    }
    @Override public boolean onKeyUp(int code, KeyEvent event) {
        if (linked && controller.key(code, event, false)) return true;
        if (!keys.get(code)) return super.onKeyUp(code, event);
        keys.delete(code);
        QuadNative.surfaceOnKeyUp(code);
        return true;
    }
    @Override public boolean onCheckIsTextEditor() { return true; }
    @Override public InputConnection onCreateInputConnection(EditorInfo info) {
        info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        info.imeOptions = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI |
            EditorInfo.IME_FLAG_NO_FULLSCREEN;
        info.initialSelStart = info.initialSelEnd = 0;
        input = new GameInput(this);
        return input;
    }
    boolean current(GameInput candidate) { return linked && candidate == input; }
}
