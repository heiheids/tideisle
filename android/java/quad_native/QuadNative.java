package quad_native;

import android.view.Surface;

/** miniquad 0.4.11 的固定 JNI 名称。必须从创建 Activity 的同一线程调用。 */
public final class QuadNative {
    private QuadNative() {}
    public static native void activityOnCreate(Object activity);
    public static native void activityOnResume();
    public static native void activityOnPause();
    public static native void activityOnDestroy();
    public static native void surfaceOnSurfaceCreated(Surface surface);
    public static native void surfaceOnSurfaceChanged(Surface surface, int width, int height);
    public static native void surfaceOnSurfaceDestroyed(Surface surface);
    public static native void surfaceOnTouch(int id, int phase, float x, float y);
    public static native void surfaceOnKeyDown(int keycode);
    public static native void surfaceOnKeyUp(int keycode);
    public static native void surfaceOnCharacter(int codePoint);
    public static native void padState(int buttons, float lx, float ly, float rx, float ry);
    public static native void pickerResult(long requestId, int kind, int outcome, String path);
}
