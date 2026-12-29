package com.wh0ba.pitterpat_android;

final class Engine {
    static { System.loadLibrary("pitterpat"); }
    static native long create(int species,int coat,int accessory,int seed);
    static native void destroy(long handle);
    static native int frame(long handle,float seconds,float dx,float dy,int flags,float scroll,
                            float speed,float nap,int trick,int scale,int outline,int[] pixels,
                            float[] info,short[] audio);
    static native int motion(long handle,float x,float y,float z,long timestampNs,float sensitivity,
                             boolean shake,boolean gravity,float cooldown);
    static native void resetMotion(long handle);
    static native void nudge(long handle,float dx,float dy);
    static native long coatPalette(int species,int coat);
    static native String catalog();
    static native int cursor(int shape,int colour,int side,int[] pixels);
}
