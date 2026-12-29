package com.wh0ba.pitterpat_android;

import android.content.Context;
import android.content.SharedPreferences;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.os.Handler;
import android.view.Surface;

/** Samples local accelerometer values only while the overlay is visible.
 * No sensor data is saved, logged, transmitted or shared with Accessibility. */
final class MotionSensors implements SensorEventListener {
    static final String SHAKE="shake", GRAVITY="gravity", SENSITIVITY="shake_sensitivity",
        COOLDOWN="shake_cooldown", VIBRATION="shake_vibration", LOCKED_OFF="shake_locked_off";
    interface Listener { void sample(float x,float y,float z,long timestamp); }
    private final SensorManager manager;
    private final Sensor accelerometer;
    private final Handler handler;
    private final Listener listener;
    private boolean registered;
    MotionSensors(Context context,Handler handler,Listener listener) {
        this.manager=context.getSystemService(SensorManager.class);
        this.accelerometer=manager==null?null:manager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
        this.handler=handler;
        this.listener=listener;
    }
    static boolean available(Context context) {
        SensorManager sm=context.getSystemService(SensorManager.class);
        return sm!=null && sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)!=null;
    }
    static boolean enabled(SharedPreferences prefs) {
        return prefs.getBoolean(SHAKE,true) || prefs.getBoolean(GRAVITY,false);
    }
    boolean active() { return registered; }
    void enable(boolean enabled) {
        if(enabled==registered || accelerometer==null) return;
        if(enabled) registered=manager.registerListener(this,accelerometer,SensorManager.SENSOR_DELAY_GAME,handler);
        else {
            registered=false;
            manager.unregisterListener(this);
        }
    }
    @Override public void onAccuracyChanged(Sensor sensor,int accuracy) { }
    @Override public void onSensorChanged(SensorEvent event) {
        if(registered && event.sensor.getType()==Sensor.TYPE_ACCELEROMETER && event.values.length>=3)
            listener.sample(event.values[0],event.values[1],event.values[2],event.timestamp);
    }
    // Android sensor values are in the device's natural orientation with +Y up.
    // The bridge expects acceleration along the current screen's +X right, +Y down.
    static float[] screenAxes(float x,float y,float z,int rotation) {
        switch(rotation) {
            case Surface.ROTATION_90: return new float[]{y,x,z};
            case Surface.ROTATION_180: return new float[]{-x,y,z};
            case Surface.ROTATION_270: return new float[]{-y,-x,z};
            default: return new float[]{x,-y,z};
        }
    }
}
