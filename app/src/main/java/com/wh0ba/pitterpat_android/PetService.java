package com.wh0ba.pitterpat_android;

import android.app.*;
import android.content.*;
import android.content.res.Configuration;
import android.graphics.*;
import android.os.*;
import android.provider.Settings;
import android.view.*;
import android.widget.*;
import static android.view.WindowManager.LayoutParams.*;

public final class PetService extends Service implements SharedPreferences.OnSharedPreferenceChangeListener, CatView.Stage {
    public static final String ACTION_START="start", ACTION_SHOW="show", ACTION_HIDE="hide", ACTION_STOP="stop";
    static final String HEAD_ONLY="head_only_touch";
    static final String KEEP_NOTIFICATION="keep_controls_notification";
    static final String ACTION_NOTIFICATION_DISMISSED="com.wh0ba.pitterpat_android.NOTIFICATION_DISMISSED";
    private static PetService current;
    private final Handler notificationHandler=new Handler(Looper.getMainLooper());
    private final Runnable restoreNotification=()->{
        if(current!=this || !this.prefs.getBoolean(KEEP_NOTIFICATION,true) || !Settings.canDrawOverlays(this)
                || !this.nm.areNotificationsEnabled()) return;
        NotificationChannel controls=this.nm.getNotificationChannel("pet");
        if(controls!=null && controls.getImportance()!=NotificationManager.IMPORTANCE_NONE)
            this.nm.notify(10,notification());
    };
    private final Handler handler = new Handler(Looper.getMainLooper());
    private WindowManager wm;
    private final Rect tableBounds=new Rect(), houseBounds=new Rect();
    private PicnicView table,house;
    private boolean picnic,flying;
    private float originX,originY,flightX,flightY;
    private long launchTime,biteTime;
    private int bites,restStep;
    private static final int FLIGHT_MS=220, BITE_MS=800;
    private WindowManager.LayoutParams params, cursorParams;
    private CatView cat;
    private View headTouch;
    private WindowManager.LayoutParams headParams;
    private Hold holdListener;
    private float maxObscuring=.8f;
    private static final float HEAD_ALPHA=OverlayOpacity.HEAD_ALPHA;
    private boolean headOnly() { return prefs.getBoolean(HEAD_ONLY,true); }
    private float bodyAlpha(boolean passive) {
        return OverlayOpacity.effective(prefs.getInt(OverlayOpacity.KEY,OverlayOpacity.DEFAULT),
            Build.VERSION.SDK_INT>=31,passive,headOnly(),maxObscuring);
    }
    private float passiveAuxMax() { return Build.VERSION.SDK_INT<31?.75f:Math.max(0,Math.min(.75f,maxObscuring-.02f)); }
    private static boolean overlaps(WindowManager.LayoutParams a,WindowManager.LayoutParams b) {
        return a!=null && b!=null && a.x<b.x+b.width && b.x<a.x+a.width &&
            a.y<b.y+b.height && b.y<a.y+a.height;
    }
    private void applyPetTouchMode() {
        if(params==null) return;
        if(locked || hidden || immersive || headOnly()) {
            params.flags|=FLAG_NOT_TOUCHABLE;
            params.alpha=bodyAlpha(true);
        } else {
            params.flags&=~FLAG_NOT_TOUCHABLE;
            params.alpha=bodyAlpha(false);
        }
    }
    private boolean headEligible() {
        return headOnly() && cat!=null && awake && !locked && !hidden && !immersive && !flying;
    }
    private void removeHeadTouch() {
        if(headTouch!=null && headTouch.getParent()!=null) {
            try { wm.removeViewImmediate(headTouch); } catch(RuntimeException ignored) { }
        }
        headTouch=null; headParams=null;
    }
    private void updateHeadTouch(float[] f,float factor,int scale,float anchorX,float anchorY) {
        if(!headEligible()) { removeHeadTouch(); return; }
        if(f.length<14 || !Float.isFinite(f[12]) || !Float.isFinite(f[13])) {
            if(!held) removeHeadTouch();
            return;
        }
        // The native renderer gives the moving projected head crown (not a
        // generic fraction of the animal's body). Keep a tiny area just below
        // it, constrained by visible ink, screen bounds and the current pose.
        float headX=anchorX+(f[12]-f[4])*factor;
        float crownY=anchorY+(f[13]-f[5])*factor;
        float visualUnit=factor*scale;
        int side=Math.round(Math.max(dp(20),Math.min(dp(42),visualUnit*.34f)));
        int left=Math.max(0,(int)Math.floor(anchorX+(f[8]-f[4])*factor));
        int top=Math.max(0,(int)Math.floor(anchorY+(f[9]-f[5])*factor));
        int right=Math.min(width,(int)Math.ceil(anchorX+(f[10]-f[4])*factor));
        int bottom=Math.min(height,(int)Math.ceil(anchorY+(f[11]-f[5])*factor));
        int w=Math.min(side,right-left), h=Math.min(side,bottom-top);
        if(w<=0 || h<=0) { if(!held) removeHeadTouch(); return; }
        int x=limit(Math.round(headX-w*.5f),left,right-w);
        int y=limit(Math.round(crownY+h*.1f),top,bottom-h);
        if(headTouch==null) {
            headTouch=new View(this);
            headTouch.setContentDescription("Pet head. Double-tap to roam or hold for picnic.");
            headTouch.setOnTouchListener(holdListener);
            headTouch.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            headParams=window(w,h,TYPE_APPLICATION_OVERLAY);
            // The rendered pet is a separate non-touchable overlay. This
            // transparent window is the only area receiving actual touches.
            headParams.alpha=HEAD_ALPHA;
            headParams.x=x; headParams.y=y;
            try { wm.addView(headTouch,headParams); } catch(RuntimeException unavailable) { removeHeadTouch(); }
        } else if(headParams.x!=x || headParams.y!=y || headParams.width!=w || headParams.height!=h) {
            headParams.x=x; headParams.y=y; headParams.width=w; headParams.height=h;
            try { wm.updateViewLayout(headTouch,headParams); } catch(RuntimeException unavailable) {
                if(!held) removeHeadTouch();
            }
        }
    }
    private ImageView cursor;
    private int hotspot;
    private SharedPreferences prefs;
    private boolean hidden, held, awake, locked, immersive, targeting, pressing;
    private int width,height;
    private float x,y,tx,ty,unit;
    private NotificationManager nm;
    private MotionSensors motionSensors;
    private AdhkarView adhkar;
    private WindowManager.LayoutParams adhkarParams;
    private float speechHeadX=Float.NaN,speechHeadY=Float.NaN;
    private final Roam roam=new Roam(new java.util.Random());
    private boolean roamEligible() {
        return current==this && cat!=null && awake && !hidden && !locked && !immersive &&
            !held && !picnic && !flying && prefs.getBoolean(Roam.ENABLED,true);
    }
    private final Runnable roamTick=new Runnable() {
        @Override public void run() {
            if(!roamEligible()) { stopRoam(true); return; }
            long now=SystemClock.uptimeMillis();
            if(roam.remaining(now)==0) { stopRoam(true); return; }
            int left=0,right=width,top=dp(28),bottom=height-dp(40);
            if(Build.VERSION.SDK_INT>=30) {
                Insets in=wm.getCurrentWindowMetrics().getWindowInsets().getInsetsIgnoringVisibility(
                    WindowInsets.Type.statusBars()|WindowInsets.Type.displayCutout()|WindowInsets.Type.navigationBars());
                left=in.left; right=width-in.right;
                top=Math.max(top,in.top); bottom=Math.min(bottom,height-in.bottom);
            }
            float margin=Math.min(unit*.75f,Math.max(0,(right-left)*.25f));
            float upper=Math.min(unit,Math.max(0,(bottom-top)*.35f));
            float lower=Math.min(unit*.4f,Math.max(0,(bottom-top)*.15f));
            if(roam.update(now,x,y,left+margin,top+upper,right-margin,bottom-lower,unit)) {
                tx=roam.targetX; ty=roam.targetY; targeting=true; pressing=false;
                cat.aim((tx-x)/unit,(ty-y)/unit,false,false,0);
            }
            handler.postDelayed(this,Math.min(100,roam.remaining(now)));
        }
    };
    private void startRoam() {
        if(!roamEligible()) return;
        dismissCursor();
        cat.cancelDemo();
        cat.resetPose();
        if(prefs.getBoolean(MotionSensors.GRAVITY,false)) cat.resetMotion();
        roam.start(SystemClock.uptimeMillis(),prefs.getInt(Roam.SECONDS,Roam.DEFAULT_SECONDS));
        handler.removeCallbacks(roamTick);
        roamTick.run();
    }
    private void stopRoam(boolean clearAim) {
        handler.removeCallbacks(roamTick);
        if(!roam.active()) return;
        roam.stop();
        targeting=pressing=false;
        if(clearAim && cat!=null) cat.trick(-1);
    }
    private final java.util.Random adhkarRandom=new java.util.Random();
    private boolean adhkarScheduled;
    private int lastAdhkar=-1;
    private boolean adhkarEligible() {
        return current==this && cat!=null && cat.motionVisible() && awake && !hidden &&
            !locked && !immersive && !held && !flying && prefs.getBoolean(AdhkarView.ENABLED,false);
    }
    private final Runnable sayAdhkar=()->{
        adhkarScheduled=false;
        if(!adhkarEligible()) return;
        int next=adhkarRandom.nextInt(AdhkarView.PHRASES.length);
        if(next==lastAdhkar) next=(next+1+adhkarRandom.nextInt(AdhkarView.PHRASES.length-1))%AdhkarView.PHRASES.length;
        lastAdhkar=next;
        showAdhkar(AdhkarView.PHRASES[next]);
        scheduleAdhkar();
    };
    private final Runnable hideAdhkar=this::removeAdhkar;
    private void scheduleAdhkar() {
        if(!adhkarEligible() || adhkarScheduled) return;
        int base=Math.max(15,Math.min(300,prefs.getInt(AdhkarView.INTERVAL,60)));
        adhkarScheduled=true;
        handler.postDelayed(sayAdhkar,(base/2+adhkarRandom.nextInt(base+1))*1000L);
    }
    private void syncAdhkar() {
        if(adhkarEligible()) scheduleAdhkar(); else stopAdhkar();
    }
    private void stopAdhkar() {
        handler.removeCallbacks(sayAdhkar);
        adhkarScheduled=false;
        removeAdhkar();
    }
    private void removeAdhkar() {
        handler.removeCallbacks(hideAdhkar);
        if(adhkar!=null && adhkar.getParent()!=null) {
            try { wm.removeViewImmediate(adhkar); } catch(RuntimeException ignored) { }
        }
        adhkar=null;
        adhkarParams=null;
    }
    private void showAdhkar(String phrase) {
        if(!adhkarEligible() || cursor!=null || params==null || params.width<=1 || !Float.isFinite(speechHeadY)) return;
        removeAdhkar();
        int captionSpace=width-dp(16);
        if(Build.VERSION.SDK_INT>=30) {
            Insets in=wm.getCurrentWindowMetrics().getWindowInsets().getInsetsIgnoringVisibility(
                WindowInsets.Type.displayCutout()|WindowInsets.Type.navigationBars());
            captionSpace-=in.left+in.right;
        }
        adhkar=new AdhkarView(this,phrase,prefs.getInt(AdhkarView.SIZE,AdhkarView.SIZE_DEFAULT),Math.max(1,captionSpace));
        adhkarParams=window(adhkar.captionWidth,adhkar.captionHeight,TYPE_APPLICATION_OVERLAY);
        // This small overlay never receives input. Stay within Android's maximum
        // obscuring opacity and place it outside the pet's own touch window.
        adhkarParams.flags|=FLAG_NOT_TOUCHABLE;
        adhkarParams.alpha=headOnly()?passiveAuxMax():.75f;
        try {
            positionAdhkar();
            wm.addView(adhkar,adhkarParams);
            handler.postDelayed(hideAdhkar,3500);
        } catch(RuntimeException unavailable) { removeAdhkar(); }
    }
    private void positionAdhkar() {
        if(adhkar==null || params==null) return;
        int oldX=adhkarParams.x,oldY=adhkarParams.y;
        int top=dp(28),bottom=height-dp(40),gap=dp(5),left=0,right=width;
        if(Build.VERSION.SDK_INT>=30) {
            Insets in=wm.getCurrentWindowMetrics().getWindowInsets().getInsetsIgnoringVisibility(
                WindowInsets.Type.statusBars()|WindowInsets.Type.displayCutout()|WindowInsets.Type.navigationBars());
            top=Math.max(top,in.top);
            bottom=Math.min(bottom,height-in.bottom);
            left=in.left; right=width-in.right;
        }
        if(adhkarParams.height>bottom-top || adhkarParams.width>right-left)
            throw new IllegalStateException("Caption too large for safe screen area");
        // The renderer supplies a projected head crown. Stay above the actual
        // animal rather than the large transparent canvas around it.
        if(!Float.isFinite(speechHeadX) || !Float.isFinite(speechHeadY))
            throw new IllegalStateException("No visible crown");
        int yAbove=Math.round(speechHeadY)-adhkarParams.height-gap;
        // In head-only mode never stack an opaque bubble over the passive
        // pet window (its transparent canvas counts as obscuring too).
        if(headOnly()) yAbove=Math.min(yAbove,params.y-adhkarParams.height-gap);
        if(yAbove<top || yAbove+adhkarParams.height>bottom)
            throw new IllegalStateException("No safe space above head");
        adhkarParams.x=limit(Math.round(speechHeadX-adhkarParams.width*.5f),left,
            Math.max(left,right-adhkarParams.width));
        adhkarParams.y=yAbove;
        adhkar.pointTailAt(speechHeadX-adhkarParams.x);
        if(adhkar.getParent()!=null && (oldX!=adhkarParams.x || oldY!=adhkarParams.y))
            wm.updateViewLayout(adhkar,adhkarParams);
    }
    private boolean motionEligible() {
        return current==this && cat!=null && cat.motionVisible() && awake && !hidden && !immersive &&
            !held && !flying && (!locked || !prefs.getBoolean(MotionSensors.LOCKED_OFF,true)) &&
            MotionSensors.enabled(prefs);
    }
    private void syncMotion() {
        syncAdhkar();
        if(motionSensors==null) return;
        boolean wanted=motionEligible();
        if(!wanted && motionSensors.active() && cat!=null) cat.resetMotion();
        motionSensors.enable(wanted);
    }
    @Override public void motionVisibilityChanged() { syncMotion(); }
    private void motionSample(float rawX,float rawY,float rawZ,long timestamp) {
        if(!motionEligible()) { syncMotion(); return; }
        float[] a=MotionSensors.screenAxes(rawX,rawY,rawZ,wm.getDefaultDisplay().getRotation());
        cat.motion(a[0],a[1],a[2],timestamp,prefs.getFloat(MotionSensors.SENSITIVITY,1f),
            prefs.getBoolean(MotionSensors.SHAKE,true),!picnic && !roam.active() && prefs.getBoolean(MotionSensors.GRAVITY,false),
            prefs.getInt(MotionSensors.COOLDOWN,2));
    }
    @Override public void reaction(int code) {
        if(!motionEligible() || !prefs.getBoolean(MotionSensors.SHAKE,true) || code<1 || code>4) return;
        stopRoam(false);
        targeting=pressing=false;
        dismissCursor();
        // Leave the native scene intact: it is already performing the reaction.
        cat.trick(-1);
        if(picnic && table!=null) {
            handler.removeCallbacks(meal);
            table.dropMeal();
            bites=0;
            biteTime=SystemClock.uptimeMillis()-BITE_MS;
            handler.postDelayed(meal,code==4?7500:code==3?5000:3000);
        }
        if(!locked && prefs.getBoolean(MotionSensors.VIBRATION,false)) {
            Vibrator vibrator=getSystemService(Vibrator.class);
            if(vibrator!=null && vibrator.hasVibrator()) {
                long duration=code==4?80:code==3?55:code==2?40:25;
                try { vibrator.vibrate(VibrationEffect.createOneShot(duration,VibrationEffect.DEFAULT_AMPLITUDE)); }
                catch(RuntimeException ignored) { } // device policy or hardware may suppress haptics
            }
        }
    }
    public static boolean isRunning() { return current!=null; }
    static boolean listening() { return current!=null && current.awake && !current.locked && !current.hidden && !current.held && !current.immersive && !current.picnic && !current.flying && !current.roam.active(); }
    static void point(float px,float py) { if(listening()) current.go(px,py,true,false,0); }
    static void touch(MotionEvent e) {
        if(!listening()) return;
        int a=e.getActionMasked();
        current.go(e.getRawX(),e.getRawY(),a==MotionEvent.ACTION_DOWN,
            a==MotionEvent.ACTION_DOWN || a==MotionEvent.ACTION_MOVE,e.getAxisValue(MotionEvent.AXIS_VSCROLL));
    }
    static void trick(int index) {
        if(listening() && current.cat!=null) {
            current.targeting=false;
            current.cat.trick(index);
        }
    }
    static void demoHide() { if(listening() && current.cat!=null) current.cat.demoHide(); }
    @Override public boolean audible() { return !locked && !hidden && !immersive; }
    private int dp(int d) { return Math.round(d*getResources().getDisplayMetrics().density); }
    private final BroadcastReceiver screen = new BroadcastReceiver() {
        public void onReceive(Context c, Intent i) {
            updateScreen(!Intent.ACTION_SCREEN_OFF.equals(i.getAction()));
            rebuild();
        }
    };
    @Override public void onCreate() {
        super.onCreate();
        wm=getSystemService(WindowManager.class);
        maxObscuring=OverlayOpacity.maximum(this);
        nm=getSystemService(NotificationManager.class);
        motionSensors=new MotionSensors(this,handler,this::motionSample);
        nm.createNotificationChannel(new NotificationChannel("pet","Pet controls",NotificationManager.IMPORTANCE_LOW));
        prefs=getSharedPreferences("pet",MODE_PRIVATE);
        SpeciesChoice.migrate(prefs);
        prefs.registerOnSharedPreferenceChangeListener(this);
        IntentFilter filter=new IntentFilter(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_SCREEN_ON);
        filter.addAction(Intent.ACTION_USER_PRESENT);
        registerReceiver(screen,filter);
        updateScreen(getSystemService(PowerManager.class).isInteractive());
    }
    private void updateScreen(boolean interactive) {
        locked=getSystemService(KeyguardManager.class).isKeyguardLocked();
        awake=interactive && (!locked || prefs.getBoolean("lockscreen",false));
    }
    @Override public IBinder onBind(Intent i) { return null; }
    @Override public int onStartCommand(Intent i,int flags,int id) {
        String action=i==null?ACTION_START:i.getAction();
        if(ACTION_NOTIFICATION_DISMISSED.equals(action)) {
            // A swipe is not a request to show/hide the pet or restart the service.
            // Only an extant foreground session can restore its controls.
            if(current!=this) { stopSelf(id); return START_NOT_STICKY; }
            notificationHandler.removeCallbacks(restoreNotification);
            notificationHandler.postDelayed(restoreNotification,350);
            return START_NOT_STICKY;
        }
        if(ACTION_STOP.equals(action) || !Settings.canDrawOverlays(this)) {
            notificationHandler.removeCallbacks(restoreNotification);
            stopSelf(); return START_NOT_STICKY;
        }
        current=this;
        boolean requested=ACTION_HIDE.equals(action) || (prefs.getBoolean("paused",false) && !ACTION_SHOW.equals(action));
        if(cat==null) hidden=requested;
        startForeground(10,notification());
        if(cat==null) rebuild();
        hide(requested);
        return START_NOT_STICKY;
    }
    private PendingIntent command(String a) {
        return PendingIntent.getService(this,0,new Intent(this,PetService.class).setAction(a),PendingIntent.FLAG_IMMUTABLE);
    }
    private Notification notification() {
        boolean visibleOnLock=prefs.getBoolean("lockscreen",false);
        Notification.Builder builder=new Notification.Builder(this,"pet").setSmallIcon(R.drawable.paw)
            .setVisibility(visibleOnLock?Notification.VISIBILITY_PUBLIC:Notification.VISIBILITY_PRIVATE);
        if(visibleOnLock && !hidden) builder.setLargeIcon(LockPortrait.get(this));
        if(prefs.getBoolean(KEEP_NOTIFICATION,true))
            builder.setDeleteIntent(command(ACTION_NOTIFICATION_DISMISSED));
        if(Build.VERSION.SDK_INT>=31)
            builder.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE);
        return builder
            .setContentTitle(hidden?"Your pet is home":picnic?"Picnic time":"PitterPat is here")
            .setContentText(hidden?"Tap to bring your pet back.":picnic?"Tap the pet to leave the picnic.":(headOnly()?"Tap the head; the body lets touches through.":"Double-tap to roam or hold for a picnic."))
            .setContentIntent(hidden?command(ACTION_SHOW):PendingIntent.getActivity(this,0,new Intent(this,MainActivity.class),PendingIntent.FLAG_IMMUTABLE))
            .setOnlyAlertOnce(true).setOngoing(true)
            .addAction(R.drawable.paw,hidden?"Show":"Hide",command(hidden?ACTION_SHOW:ACTION_HIDE))
            .addAction(R.drawable.paw,"Stop",command(ACTION_STOP)).build();
    }
    private void hide(boolean value) {
        stopRoam(true);
        if(picnic) leavePicnic();
        cancelFlight();
        removeTargets();
        hidden=value;
        if(value) { if(holdListener!=null) holdListener.cancel(); removeHeadTouch(); }
        held=targeting=pressing=false;
        prefs.edit().putBoolean("hidden",hidden).putBoolean("paused",hidden).apply();
        if(cat!=null) {
            cat.cancelDemo();
            cat.away(value || immersive);
            if(value && locked) cat.setVisibility(View.INVISIBLE);
            if(!value && !immersive) cat.setVisibility(View.VISIBLE);
            if(value || locked) dismissCursor();
            applyPetTouchMode();
            place();
        }
        syncMotion();
        nm.notify(10,notification());
    }
    private void removeTargets() {
        if(table!=null && table.getParent()!=null) wm.removeViewImmediate(table);
        if(house!=null && house.getParent()!=null) wm.removeViewImmediate(house);
        table=house=null;
    }
    private void clear() {
        stopRoam(true);
        stopAdhkar();
        speechHeadX=speechHeadY=Float.NaN;
        if(motionSensors!=null) motionSensors.enable(false);
        if(cat!=null) cat.resetMotion();
        if(holdListener!=null) holdListener.cancel();
        removeHeadTouch();
        holdListener=null;
        handler.removeCallbacksAndMessages(null);
        held=targeting=pressing=immersive=false;
        dismissCursor();
        if(cat!=null && cat.getParent()!=null) wm.removeViewImmediate(cat);
        cat=null;
        removeTargets();
        flying=false;
    }
    private WindowManager.LayoutParams window(int w,int h,int type) {
        WindowManager.LayoutParams p=new WindowManager.LayoutParams(w,h,type,
            FLAG_NOT_FOCUSABLE|FLAG_NOT_TOUCH_MODAL|FLAG_LAYOUT_IN_SCREEN,PixelFormat.TRANSLUCENT);
        p.gravity=Gravity.TOP|Gravity.LEFT;
        if(Build.VERSION.SDK_INT>=30) {
            p.setFitInsetsTypes(0);
            p.layoutInDisplayCutoutMode=LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
        }
        return p;
    }
    private void rebuild() {
        clear();
        if(!Settings.canDrawOverlays(this)) { stopSelf(); return; }
        prefs.edit().putBoolean("running",true).putBoolean("hidden",hidden).apply();
        if(!awake || (locked && hidden)) return;
        Point display=new Point();
        wm.getDefaultDisplay().getRealSize(display);
        width=display.x; height=display.y;
        resize();
        if(x==0 && y==0) { x=width*.68f; y=height*.6f; }
        cat=new CatView(this,this);
        cat.setContentDescription("PitterPat. Double-tap the head to roam. Hold for a picnic. Drag or toss to the house to hide.");
        params=window(1,1,TYPE_APPLICATION_OVERLAY);
        applyPetTouchMode();
        holdListener=new Hold();
        if(!locked && !headOnly()) cat.setOnTouchListener(holdListener);
        if(Build.VERSION.SDK_INT>=30) cat.setOnApplyWindowInsetsListener((v,i)->{
            boolean covered=!locked && prefs.getBoolean("fullscreen",false)
                    && i.getInsetsIgnoringVisibility(WindowInsets.Type.statusBars()).top>0
                    && !i.isVisible(WindowInsets.Type.statusBars());
            if(immersive!=covered && v==cat) {
                immersive=covered;
                cat.away(hidden || covered);
                if(covered) {
                    if(holdListener!=null) holdListener.cancel();
                    removeHeadTouch();
                    stopRoam(true);
                    dismissCursor();
                    held=targeting=pressing=false;
                    cancelFlight();
                    removeTargets();
                    handler.removeCallbacks(meal);
                } else if(!hidden) {
                    cat.setVisibility(View.VISIBLE);
                    if(picnic) resumePicnic();
                }
                applyPetTouchMode();
                place();
                syncMotion();
            }
            return i;
        });
        try { wm.addView(cat,params); }
        catch(RuntimeException e) { cat=null; if(!locked) stopSelf(); return; }
        if(hidden) cat.away(true);
        else if(picnic && !locked) resumePicnic();
        syncMotion();
    }
    private void resize() {
        unit=Math.min(dp(prefs.getInt("size",96)),Math.min(width,height)*.57f);
    }
    private void layoutTargets() {
        int top=dp(28), bottom=height-dp(40), left=0, right=0;
        if(Build.VERSION.SDK_INT>=30) {
            Insets in=wm.getCurrentWindowMetrics().getWindowInsets().getInsetsIgnoringVisibility(
                WindowInsets.Type.statusBars()|WindowInsets.Type.displayCutout()|WindowInsets.Type.navigationBars());
            top=Math.max(top,in.top);
            bottom=Math.min(bottom,height-in.bottom);
            left=in.left; right=in.right;
        }
        int twDp=PicnicView.widthDp(false,prefs.getInt(PicnicView.TABLE_SIZE,PicnicView.TABLE_DEFAULT));
        int hwDp=PicnicView.widthDp(true,prefs.getInt(PicnicView.HOUSE_SIZE,PicnicView.HOUSE_DEFAULT));
        float ratio=Math.min(getResources().getDisplayMetrics().density,
            Math.min(Math.max(1,width-left-right)/(twDp+hwDp+40f),
                Math.max(1,bottom-top)/(34f+Math.max(twDp*84f/108f,hwDp*84f/80f))));
        int margin=Math.round(12*ratio),
            tw=Math.max(1,Math.round(twDp*ratio)), hw=Math.max(1,Math.round(hwDp*ratio));
        int row=top+Math.round(34*ratio);
        tableBounds.set(left+margin,row,left+margin+tw,row+PicnicView.heightForWidth(false,tw));
        houseBounds.set(width-right-margin-hw,row,width-right-margin,row+PicnicView.heightForWidth(true,hw));
    }
    private void updateTarget(PicnicView view,Rect bounds) {
        if(view==null || view.getParent()==null) return;
        WindowManager.LayoutParams layout=(WindowManager.LayoutParams)view.getLayoutParams();
        layout.x=bounds.left; layout.y=bounds.top;
        layout.width=bounds.width(); layout.height=bounds.height();
        layout.alpha=passiveAuxMax();
        wm.updateViewLayout(view,layout);
    }
    private void resizeFurniture() {
        if(cat==null || flying || table==null) return;
        layoutTargets();
        if(!picnic) {
            try { updateTarget(table,tableBounds); updateTarget(house,houseBounds); }
            catch(RuntimeException unavailable) { removeTargets(); }
        }
    }
    private PicnicView target(Rect r,boolean home) {
        PicnicView v=new PicnicView(this,home);
        // Draw the two drop targets into the same passive surface as the pet
        // in head-only mode. Multiple overlapping opaque overlay windows
        // would otherwise block touches or force the artwork to fade.
        if(headOnly()) return v;
        WindowManager.LayoutParams p=window(r.width(),r.height(),TYPE_APPLICATION_OVERLAY);
        p.x=r.left; p.y=r.top;
        p.flags|=FLAG_NOT_TOUCHABLE;
        p.alpha=passiveAuxMax();
        wm.addView(v,p);
        return v;
    }
    private void offerTargets() {
        if(locked || !held || picnic || hidden || immersive || table!=null) return;
        dismissCursor();
        layoutTargets();
        try {
            table=target(tableBounds,false);
            house=target(houseBounds,true);
        } catch(RuntimeException unavailable) {
            removeTargets();
        }
    }
    private boolean over(Rect r,float px,float py) {
        int pad=dp(10);
        return px>=r.left-pad && px<r.right+pad && py>=r.top-pad && py<r.bottom+pad;
    }
    // A fling must be fast, head towards the doorway and cross it within 380 ms.
    private boolean thrownHome(float px,float py,float vx,float vy) {
        float speed2=vx*vx+vy*vy;
        if(speed2<Math.pow(dp(650),2)) return false;
        float t=((houseBounds.exactCenterX()-px)*vx+(houseBounds.exactCenterY()-py)*vy)/speed2;
        return t>0 && t<=.38f && over(houseBounds,px+t*vx,py+t*vy);
    }
    private final Runnable land=()->{ if(flying) hide(true); };
    private void cancelFlight() {
        handler.removeCallbacks(land);
        flying=false;
    }
    private void flyHome() {
        removeHeadTouch();
        held=targeting=pressing=false;
        cat.trick(-1);
        flying=true;
        flightX=x; flightY=y;
        launchTime=SystemClock.uptimeMillis();
        house.highlight(true);
        handler.postDelayed(land,FLIGHT_MS);
        syncMotion();
    }

    // Every row uses stable native species IDs (removed ID 22 is reserved). Native dining,
    // quiet, social and sleep moves are selected by index for each animal.
    private static final int[][] PICNIC_MOVES={
        {2,0,7,3},{2,1,3,5},{2,4,1,6},{2,4,7,6},{0,4,6,2},
        {2,7,5,6},{2,5,1,6},{3,2,0,5},{1,3,0,5},{2,1,4,5},
        {3,1,0,6},{2,3,7,6},{3,2,7,6},{2,0,1,6},{3,1,7,6},
        {3,0,7,6},{4,3,1,6},{7,2,3,6},{1,4,7,6},{5,3,7,6},
        {1,0,2,5},{3,2,4,6},{0,0,0,0},{3,6,7,0},{0,3,1,5},
        {1,5,8,7},{0,3,7,6},{1,4,2,6},{3,0,4,6},{0,3,2,6},
        {0,1,2,6},{0,2,3,5},{0,2,3,5},{2,3,6,5},{0,2,3,5},
        {3,1,6,5},{0,1,3,5},{0,2,1,5},{0,1,6,5},{0,1,2,5},
        {3,0,2,5},{0,1,6,5},{1,2,6,5},{2,1,6,5},{2,0,1,5},
        {2,1,6,5},{2,0,1,5},{2,0,3,5},{0,2,1,5},{0,1,4,5}
    };
    private void picnicMove(int column) {
        int species=SpeciesChoice.selected(prefs);
        if(species>=0 && species<PICNIC_MOVES.length) cat.trick(PICNIC_MOVES[species][column]);
    }
    private final Runnable meal=new Runnable() {
        @Override public void run() {
            if(!picnic || !awake || immersive || cat==null || table==null) return;
            if(bites>0) {
                bites--;
                biteTime=SystemClock.uptimeMillis();
                table.setMeal(bites>0,bites);
                if(bites>0) { handler.postDelayed(this,BITE_MS); return; }
            }
            picnicMove(1+restStep%3);
            restStep=(restStep+1)%3;
            handler.postDelayed(this,restStep==0?9000:5000);
        }
    };
    private void joinPicnic() {
        originX=x; originY=y;
        held=targeting=pressing=false;
        picnic=true; bites=4; restStep=0;
        resumePicnic();
        syncMotion();
        nm.notify(10,notification());
    }
    private void resumePicnic() {
        handler.removeCallbacks(meal);
        removeTargets();
        layoutTargets();
        table=new PicnicView(this,false);
        table.setMeal(bites>0,bites);
        biteTime=SystemClock.uptimeMillis();
        cat.cancelDemo();
        cat.away(false);
        cat.resetPose();
        picnicMove(bites>0?0:1+restStep);
        cat.setContentDescription("Tap your pet to leave the picnic.");
        handler.postDelayed(meal,bites>0?BITE_MS:5000);
    }
    private void leavePicnic() {
        handler.removeCallbacks(meal);
        picnic=false;
        removeTargets();
        x=originX; y=originY;
        if(cat!=null) {
            cat.resetPose();
            cat.setContentDescription("PitterPat. Double-tap the head to roam. Hold for a picnic. Drag or toss to the house to hide.");
        }
        syncMotion();
        nm.notify(10,notification());
    }
    private void drawDropTarget(Canvas c,PicnicView target,Rect bounds,boolean home) {
        if(target==null) return;
        c.save();
        c.translate(bounds.left-params.x,bounds.top-params.y);
        c.scale(bounds.width()/(home?80f:108f),bounds.height()/84f);
        target.drawScene(c);
        c.restore();
    }
    @Override public void background(Canvas c) {
        if(table==null || locked || immersive) return;
        if(headOnly() && !picnic) {
            drawDropTarget(c,table,tableBounds,false);
            drawDropTarget(c,house,houseBounds,true);
            return;
        }
        if(!picnic) return;
        float ui=tableBounds.width()/108f;
        c.save();
        c.translate(0,tableBounds.top-params.y);
        c.scale(ui,ui);
        table.drawScene(c);
        c.restore();
        if(bites>0 || SystemClock.uptimeMillis()-biteTime<BITE_MS) {
            double phase=Math.min(1,(SystemClock.uptimeMillis()-biteTime)/(double)BITE_MS);
            float dip=(float)(.5-.5*Math.cos(2*Math.PI*phase));
            c.translate(7*ui*dip,2*ui*dip);
            c.rotate(10*dip,tableBounds.width()*.36f,tableBounds.top-params.y+44*ui);
        }
    }
    private final class Hold implements View.OnTouchListener {
        private float ax,ay,stillX,stillY;
        private boolean drag, wasRoaming;
        private final Roam.DoubleTap taps=new Roam.DoubleTap();
        private VelocityTracker velocity;
        private final Runnable trigger=PetService.this::offerTargets;
        void cancel() {
            handler.removeCallbacks(trigger);
            taps.reset();
            if(velocity!=null) { velocity.recycle(); velocity=null; }
        }
        private void track(MotionEvent e) {
            // Local coordinates change as the overlay moves. Use screen coordinates.
            MotionEvent raw=MotionEvent.obtainNoHistory(e);
            raw.setLocation(e.getRawX(),e.getRawY());
            velocity.addMovement(raw);
            raw.recycle();
        }
        @Override public boolean onTouch(View v,MotionEvent e) {
            int action=e.getActionMasked();
            if(locked || hidden || immersive || flying ||
                (headOnly() && v!=headTouch) || (!headOnly() && v!=cat)) return false;
            float px=e.getRawX(),py=e.getRawY();
            if(action==MotionEvent.ACTION_DOWN) {
                if(held) return false;
                wasRoaming=roam.active();
                if(wasRoaming) { stopRoam(true); taps.reset(); }
                held=true; drag=false;
                syncMotion();
                ax=stillX=px; ay=stillY=py;
                if(velocity!=null) velocity.recycle();
                velocity=VelocityTracker.obtain();
                track(e);
                if(!picnic) {
                    go(x,y-unit*.25f,true,true,0);
                    handler.postDelayed(trigger,500);
                }
                return true;
            }
            if(!held || velocity==null) return false;
            track(e);
            if(Math.hypot(px-ax,py-ay)>ViewConfiguration.get(v.getContext()).getScaledTouchSlop()) drag=true;
            if(action==MotionEvent.ACTION_MOVE && !picnic) {
                float tolerance=Math.max(dp(2),ViewConfiguration.get(v.getContext()).getScaledTouchSlop()*.5f);
                if(table==null && Math.hypot(px-stillX,py-stillY)>tolerance) {
                    stillX=px; stillY=py;
                    handler.removeCallbacks(trigger);
                    handler.postDelayed(trigger,500);
                }
            }
            if(action==MotionEvent.ACTION_MOVE && !picnic && drag) {
                go(px,py,false,true,0);
                if(table!=null) {
                    table.highlight(over(tableBounds,px,py));
                    house.highlight(over(houseBounds,px,py));
                }
            }
            if(action==MotionEvent.ACTION_UP || action==MotionEvent.ACTION_CANCEL) {
                handler.removeCallbacks(trigger);
                held=false;
                boolean released=action==MotionEvent.ACTION_UP;
                velocity.computeCurrentVelocity(1000);
                float vx=velocity.getXVelocity(),vy=velocity.getYVelocity();
                velocity.recycle(); velocity=null;
                boolean plainTap=released && !drag && !picnic && table==null && house==null && !wasRoaming;
                boolean doubleTap=false;
                if(plainTap && prefs.getBoolean(Roam.ENABLED,true)) {
                    ViewConfiguration config=ViewConfiguration.get(v.getContext());
                    doubleTap=taps.tap(e.getDownTime(),e.getEventTime(),px,py,
                        ViewConfiguration.getDoubleTapTimeout(),config.getScaledDoubleTapSlop());
                } else taps.reset();
                if(picnic) {
                    if(released && !drag) leavePicnic();
                } else if(released && table!=null && (!drag || over(tableBounds,px,py))) {
                    joinPicnic();
                } else if(released && house!=null && (over(houseBounds,px,py) || thrownHome(px,py,vx,vy))) {
                    flyHome();
                } else {
                    removeTargets();
                    go(tx,ty,false,false,0);
                    if(doubleTap) startRoam();
                }
                syncMotion();
            }
            return true;
        }
    }
    private void place() {
        if(cat==null || cat.getParent()==null) return;
        if(headOnly()) {
            // Remove overlapping secondary overlays before moving the body.
            // Drop targets use this same surface, so no fading is necessary.
            if(overlaps(adhkarParams,params)) removeAdhkar();
            if(cursor!=null && overlaps(cursorParams,params)) dismissCursor();
        }
        try { wm.updateViewLayout(cat,params); }
        catch(RuntimeException e) { stopSelf(); return; }
        if(adhkar!=null) {
            if(!adhkarEligible()) removeAdhkar();
            else {
                try { positionAdhkar(); } catch(RuntimeException unavailable) { removeAdhkar(); }
            }
        }
    }
    private void go(float px,float py,boolean click,boolean down,float scroll) {
        if(cat==null || locked || hidden || immersive) return;
        tx=px; ty=py; pressing=down; targeting=true;
        cat.aim((px-x)/unit,(py-y)/unit,click,down,scroll);
        if(!held && prefs.getInt("cursor",0)>0) marker(px,py);
    }
    private final Runnable expire=this::dismissCursor;
    private void dismissCursor() {
        handler.removeCallbacks(expire);
        if(cursor!=null && cursor.getParent()!=null) wm.removeViewImmediate(cursor);
        cursor=null;
    }
    private void marker(float px,float py) {
        // Two overlapping passive windows could exceed Android's allowed
        // combined obscuring opacity. Do not show the caption over a marker.
        removeAdhkar();
        int side=dp(26);
        if(cursor==null) {
            int[] argb=new int[side*side];
            hotspot=Engine.cursor(prefs.getInt("cursor",1)-1,prefs.getInt("color",0),side,argb);
            if(hotspot<0) return;
            cursor=new ImageView(this);
            cursor.setImageBitmap(Bitmap.createBitmap(argb,side,side,Bitmap.Config.ARGB_8888));
            cursorParams=window(side,side,TYPE_APPLICATION_OVERLAY);
            cursorParams.flags|=FLAG_NOT_TOUCHABLE;
            cursorParams.alpha=headOnly()?passiveAuxMax():.72f;
        }
        cursorParams.x=Math.round(px)-(hotspot>>>16);
        cursorParams.y=Math.round(py)-(hotspot&65535);
        if(headOnly() && overlaps(cursorParams,params)) { dismissCursor(); return; }
        try {
            if(cursor.getParent()==null) wm.addView(cursor,cursorParams);
            else wm.updateViewLayout(cursor,cursorParams);
        } catch(RuntimeException ignored) { dismissCursor(); return; }
        handler.removeCallbacks(expire);
        handler.postDelayed(expire,850);
    }
    private static int limit(int value,int min,int max) {
        return Math.max(min,Math.min(value,max));
    }
    // Reuse the same surface across small pose changes instead of resizing on every step.
    private int extent(int pixels,int old,int max) {
        int quantum=dp(10);
        if(old>=pixels && old-pixels<2*quantum) return old;
        return limit((pixels+quantum-1)/quantum*quantum,1,max);
    }
    private void updateSpeechHead(float[] f,float factor,float screenAnchorX,float screenAnchorY) {
        if(f.length>=14 && Float.isFinite(f[12]) && Float.isFinite(f[13])) {
            speechHeadX=screenAnchorX+(f[12]-f[4])*factor;
            // The tail/ears can extend above the crown. Keep all bubble pixels
            // above the visible animal to avoid overlapping its touch surface.
            speechHeadY=screenAnchorY+(Math.min(f[13],f[9])-f[5])*factor;
        } else {
            speechHeadX=screenAnchorX+(f[8]+f[10]-2*f[4])*.5f*factor;
            speechHeadY=screenAnchorY+(f[9]-f[5])*factor;
        }
    }
    private void followSpeechHead() {
        if(adhkar!=null) try { positionAdhkar(); } catch(RuntimeException unavailable) { removeAdhkar(); }
    }
    @Override public void present(float[] f,int scale) {
        if(f[7]!=0) {
            speechHeadX=speechHeadY=Float.NaN;
            removeAdhkar();
            if(!held) removeHeadTouch();
            params.width=params.height=1;
            params.x=params.y=0;
            place();
            return;
        }
        if(f[10]<=f[8] || f[11]<=f[9]) { speechHeadX=speechHeadY=Float.NaN; removeAdhkar(); if(!held) removeHeadTouch(); return; }
        if(picnic && !locked && !immersive) {
            int top=tableBounds.top;
            float scaleUI=tableBounds.width()/108f;
            int pad=Math.min(top,Math.round(44*scaleUI));
            int left=tableBounds.left;
            int totalHeight=tableBounds.height()+pad;
            int totalWidth=tableBounds.width();
            // The table and the pet are rendered in the same window while seated.
            cat.position(totalWidth*.36f,pad+tableBounds.height()*.52f,52*scaleUI/scale,f);
            updateSpeechHead(f,52*scaleUI/scale,left+totalWidth*.36f,top+tableBounds.height()*.52f);
            if(params.x!=left || params.y!=top-pad || params.width!=totalWidth || params.height!=totalHeight) {
                params.x=left; params.y=top-pad; params.width=totalWidth; params.height=totalHeight;
                if(Build.VERSION.SDK_INT>=33 && cat.getRootSurfaceControl()!=null)
                    cat.getRootSurfaceControl().setTouchableRegion(new Region(0,Math.max(0,pad-dp(32)),totalWidth,totalHeight));
                place();
            } else followSpeechHead();
            updateHeadTouch(f,52*scaleUI/scale,scale,left+totalWidth*.36f,top+tableBounds.height()*.52f);
            return;
        }
        float wantX=x+f[0]*unit,wantY=y+f[1]*unit;
        if(flying) {
            float t=Math.min(1f,(SystemClock.uptimeMillis()-launchTime)/(float)FLIGHT_MS);
            wantX=flightX+(houseBounds.exactCenterX()-flightX)*t;
            wantY=flightY+(houseBounds.exactCenterY()-flightY)*t-dp(50)*4*t*(1-t);
        }
        x=Math.max(.35f*unit,Math.min(width-.35f*unit,wantX));
        y=Math.max(dp(28)+unit*.66f,Math.min(height-dp(40)-unit*.15f,wantY));
        if(wantX!=x || wantY!=y) cat.correct((x-wantX)/unit,(y-wantY)/unit);
        if(targeting && !hidden && !immersive) cat.aim((tx-x)/unit,(ty-y)/unit,false,pressing,0);
        float factor=unit/scale;
        // A sleeping pet must not move its Android surface when a Z appears.
        // On API 33+ the touch target can be smaller than the drawing surface.
        boolean fixed=!headOnly() && Build.VERSION.SDK_INT>=33 && cat.getRootSurfaceControl()!=null;
        int w,h,l,t;
        if(fixed) {
            w=Math.min(width,(int)Math.ceil(f[2]*factor)+2);
            h=Math.min(height,(int)Math.ceil(f[3]*factor)+2);
            l=limit(Math.round(x-f[4]*factor)-1,0,width-w);
            t=limit(Math.round(y-f[5]*factor)-1,0,height-h);
        } else {
            w=extent((int)Math.ceil((f[10]-f[8])*factor)+2,params.width,width);
            h=extent((int)Math.ceil((f[11]-f[9])*factor)+2,params.height,height);
            l=limit(Math.round(x+((f[8]+f[10])*.5f-f[4])*factor-w*.5f),0,width-w);
            t=limit(Math.round(y+((f[9]+f[11])*.5f-f[5])*factor-h*.5f),0,height-h);
        }
        if(headOnly() && !picnic && table!=null) {
            // The body and furniture have one opacity and one non-touchable
            // window. Expand only while targets are visible, preserving the
            // pet's screen anchor and the independent small head input window.
            int pad=dp(4);
            int r=Math.min(width,Math.max(l+w,Math.max(tableBounds.right,houseBounds.right)+pad));
            int b=Math.min(height,Math.max(t+h,Math.max(tableBounds.bottom,houseBounds.bottom)+pad));
            l=Math.max(0,Math.min(l,Math.min(tableBounds.left,houseBounds.left)-pad));
            t=Math.max(0,Math.min(t,Math.min(tableBounds.top,houseBounds.top)-pad));
            w=r-l; h=b-t;
        }
        cat.position(x-l,y-t,factor,f);
        updateSpeechHead(f,factor,x,y);
        if(fixed) {
            int left=(int)Math.floor(x-l+(f[8]-f[4])*factor);
            int top=(int)Math.floor(y-t+(f[9]-f[5])*factor);
            int right=(int)Math.ceil(x-l+(f[10]-f[4])*factor);
            int bottom=(int)Math.ceil(y-t+(f[11]-f[5])*factor);
            cat.getRootSurfaceControl().setTouchableRegion(new Region(left,top,right,bottom));
        }
        if(params.x!=l || params.y!=t || params.width!=w || params.height!=h) {
            params.x=l; params.y=t; params.width=w; params.height=h; place();
        } else followSpeechHead();
        updateHeadTouch(f,factor,scale,x,y);
    }
    @Override public void onSharedPreferenceChanged(SharedPreferences p,String k) {
        if(current!=this) return;
        if("lockscreen".equals(k)) {
            updateScreen(getSystemService(PowerManager.class).isInteractive());
            if(locked) rebuild();
        }
        if("lockscreen".equals(k) || "species".equals(k) || "coat".equals(k))
            nm.notify(10,notification());
        if(HEAD_ONLY.equals(k)) { rebuild(); nm.notify(10,notification()); return; }
        if(OverlayOpacity.KEY.equals(k)) { applyPetTouchMode(); place(); return; }
        if("size".equals(k)) resize();
        if(Roam.ENABLED.equals(k) && !p.getBoolean(Roam.ENABLED,true)) stopRoam(true);
        if(PicnicView.TABLE_SIZE.equals(k) || PicnicView.HOUSE_SIZE.equals(k)) resizeFurniture();
        if(KEEP_NOTIFICATION.equals(k)) {
            notificationHandler.removeCallbacks(restoreNotification);
            nm.notify(10,notification());
        }
        if("species".equals(k) && picnic && awake && !locked && !immersive)
            handler.post(()->{ if(picnic && awake && !locked && !immersive) resumePicnic(); });
        if("cursor".equals(k) || "color".equals(k)) dismissCursor();
        if("paused".equals(k) && p.getBoolean("paused",false)!=hidden) hide(!hidden);
        if("fullscreen".equals(k) && cat!=null) cat.requestApplyInsets();
        if(AdhkarView.ENABLED.equals(k) || AdhkarView.SIZE.equals(k) || AdhkarView.INTERVAL.equals(k) || "species".equals(k) || "coat".equals(k)) {
            stopAdhkar();
            syncAdhkar();
        }
        if(MotionSensors.SHAKE.equals(k) || MotionSensors.GRAVITY.equals(k) ||
            MotionSensors.SENSITIVITY.equals(k) || MotionSensors.COOLDOWN.equals(k) ||
            MotionSensors.LOCKED_OFF.equals(k)) {
            if(cat!=null) cat.resetMotion();
            syncMotion();
        }
    }
    @Override public void onConfigurationChanged(Configuration c) {
        super.onConfigurationChanged(c);
        if(current==this) rebuild();
    }
    @Override public void onDestroy() {
        current=null;
        notificationHandler.removeCallbacksAndMessages(null);
        clear();
        unregisterReceiver(screen);
        prefs.unregisterOnSharedPreferenceChangeListener(this);
        prefs.edit().putBoolean("running",false).putBoolean("hidden",false).apply();
        stopForeground(STOP_FOREGROUND_REMOVE);
        super.onDestroy();
    }
}
