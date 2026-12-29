package com.wh0ba.pitterpat_android;

import android.content.*;
import android.graphics.*;
import android.os.*;
import android.view.*;
import java.util.concurrent.*;
import java.util.ArrayDeque;

public final class CatView extends View implements SharedPreferences.OnSharedPreferenceChangeListener {
    interface Stage {
        void present(float[] info, int raster);
        boolean audible();
        void background(Canvas canvas);
        default void reaction(int code) { }
        default void motionVisibilityChanged() { }
    }
    private static final ExecutorService workers = Executors.newFixedThreadPool(2, task -> {
        Thread thread = new Thread(null,task,"Pet renderer", 4*1024*1024);
        thread.setDaemon(true);
        return thread;
    });
    private static final Handler main = new Handler(Looper.getMainLooper());
    private final SharedPreferences prefs;
    private final Voice voice = new Voice();
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG);
    private final Rect src=new Rect();
    private final RectF dest=new RectF();
    private final Stage stage;
    private Bitmap bitmap;
    private boolean visible, busy, away, pointer, clicked, pressed;
    private float dx,dy,wheel,correctX,correctY,anchorX,anchorY;
    private int raster;
    private boolean reset;
    private int move=-1;
    private long last;
    private Session session;
    // The main thread owns the bounded queue; the renderer consumes a snapshot.
    // All native calls for a scene (including motion) run on the same frame worker.
    private static final class Sample {
        final float x,y,z,sensitivity,cooldown;
        final long timestamp;
        final boolean shake,gravity;
        Sample(float x,float y,float z,long timestamp,float sensitivity,boolean shake,boolean gravity,float cooldown) {
            this.x=x; this.y=y; this.z=z; this.timestamp=timestamp; this.sensitivity=sensitivity;
            this.shake=shake; this.gravity=gravity; this.cooldown=cooldown;
        }
    }
    private final ArrayDeque<Sample> pendingMotion=new ArrayDeque<>();
    private boolean motionReset;
    private int motionGeneration;
    boolean motionVisible() { return visible && !away && session!=null && getVisibility()==VISIBLE; }
    void motion(float x,float y,float z,long timestamp,float sensitivity,boolean shake,boolean gravity,float cooldown) {
        if(!motionVisible()) return;
        if(pendingMotion.size()>=24) pendingMotion.removeFirst();
        pendingMotion.addLast(new Sample(x,y,z,timestamp,sensitivity,shake,gravity,cooldown));
        // The ordinary frame loop consumes samples without raising the FPS ceiling.
    }
    void resetMotion() {
        pendingMotion.clear();
        motionReset=true;
        motionGeneration++;
        wake();
    }
    private final Runnable drawNext=this::scheduleFrame;
    private final Runnable emerge=()->away(false);

    // A session has at most one job in flight. Only the main thread publishes its pixels.
    private static final class Session {
        final int[] pixels = new int[600*564];
        final float[] info = new float[14];
        final short[] audio = new short[60000];
        int species=-1, coat=-1, accessory=-1;
        long handle;
        void release() {
            if(handle!=0) Engine.destroy(handle);
            handle=0;
        }
        void dress(int sp,int co,int ac) {
            if(handle!=0 && sp==species && co==coat && ac==accessory) return;
            release();
            handle=Engine.create(sp,co,ac,(int)System.nanoTime()|1);
            species=sp; coat=co; accessory=ac;
        }
    }
    public CatView(Context context) { this(context,null); }
    CatView(Context context, Stage stage) {
        super(context);
        this.stage=stage;
        prefs=context.getSharedPreferences("pet",0);
    }
    @Override protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        prefs.registerOnSharedPreferenceChangeListener(this);
        session=new Session();
        visible=stage!=null || getWindowVisibility()==VISIBLE;
        if(stage!=null) stage.motionVisibilityChanged();
        wake();
    }
    @Override protected void onDetachedFromWindow() {
        prefs.unregisterOnSharedPreferenceChangeListener(this);
        visible=false;
        if(stage!=null) stage.motionVisibilityChanged();
        pendingMotion.clear();
        motionGeneration++;
        voice.stop();
        main.removeCallbacks(drawNext);
        main.removeCallbacks(emerge);
        Session retired=session;
        session=null;
        if(!busy && retired!=null) workers.execute(retired::release);
        busy=false;
        super.onDetachedFromWindow();
    }
    @Override protected void onWindowVisibilityChanged(int visibility) {
        super.onWindowVisibilityChanged(visibility);
        visible=stage!=null || visibility==VISIBLE;
        if(stage!=null) stage.motionVisibilityChanged();
        if(visible) wake();
        else { main.removeCallbacks(drawNext); voice.stop(); }
    }
    @Override public void onSharedPreferenceChanged(SharedPreferences p,String key) {
        if("sound".equals(key) && !p.getBoolean("sound",false)) voice.stop();
        if("species".equals(key)) move=-1;
        wake();
    }
    void position(float localX,float localY,float factor,float[] frame) {
        mapFrame(dest,localX,localY,factor,frame[2],frame[3],frame[4],frame[5]);
    }
    // The native canvas origin is stable, even when particles change the ink bounds.
    static void mapFrame(RectF out,float x,float y,float scale,float w,float h,float ax,float ay) {
        float left=x-ax*scale, top=y-ay*scale;
        out.set(left,top,left+w*scale,top+h*scale);
    }
    void cancelDemo() { main.removeCallbacks(emerge); }
    // Releasing a held pet would normally enter the Rust fall state and ignore
    // the first requested move. A picnic starts with its own grounded scene.
    void resetPose() {
        reset=true;
        wheel=correctX=correctY=0;
        trick(-1);
    }
    void trick(int index) { pointer=clicked=pressed=false; move=index; wake(); }
    void demoHide() {
        main.removeCallbacks(emerge);
        away(true);
        main.postDelayed(emerge,3000);
    }
    void away(boolean value) {
        away=value;
        if(value) resetMotion();
        if(stage!=null) stage.motionVisibilityChanged();
        if(value) { voice.stop(); pressed=clicked=pointer=false; move=-1; }
        wake();
    }
    void aim(float x,float y,boolean click,boolean hold,float scroll) {
        dx=x; dy=y; pointer=true;
        clicked|=click; pressed=hold; wheel+=scroll;
        if(click) wake();
    }
    void correct(float x,float y) { correctX+=x; correctY+=y; }
    private void wake() {
        if(!visible || session==null || busy) return;
        main.removeCallbacks(drawNext);
        main.post(drawNext);
    }
    private void scheduleFrame() {
        if(!visible || session==null || busy) return;
        final Session s=session;
        final long now=SystemClock.uptimeMillis();
        final float seconds=last==0?1f/60:Math.max(1,now-last)*.001f;
        last=now;
        final int species=SpeciesChoice.selected(prefs), coat=SpeciesChoice.coat(prefs),
            accessory=prefs.getInt("accessory",0), outline=prefs.getInt("outline",0);
        final int scale=Math.min(160,Math.max(72,prefs.getInt("size",96)*5/4));
        final int nap=prefs.getInt("nap_after",25), trick=move;
        final float speed=prefs.getFloat("speed",1f);
        final boolean sound=prefs.getBoolean("sound",false) && (stage==null?!PetService.isRunning():stage.audible());
        final int flags=(pointer?1:0)|(clicked?2:0)|(pressed?4:0)|(away?8:0);
        final float tx=dx,ty=dy,scroll=wheel,cx=correctX,cy=correctY;
        final boolean fresh=reset;
        final int motionEpoch=motionGeneration;
        final boolean clearMotion=motionReset;
        final Sample[] samples=pendingMotion.toArray(new Sample[0]);
        pendingMotion.clear();
        motionReset=false;
        reset=false;
        move=-1; clicked=false; wheel=correctX=correctY=0;
        busy=true;
        workers.execute(()->{
            if(fresh) s.release();
            s.dress(species,coat,accessory);
            if(clearMotion) Engine.resetMotion(s.handle);
            int strongestReaction=0;
            for(Sample sample:samples) {
                strongestReaction=Math.max(strongestReaction,Engine.motion(s.handle,sample.x,sample.y,sample.z,
                    sample.timestamp,sample.sensitivity,sample.shake,sample.gravity,sample.cooldown));
            }
            final int reaction=strongestReaction;
            if(cx!=0 || cy!=0) Engine.nudge(s.handle,cx,cy);
            int count=Engine.frame(s.handle,seconds,tx,ty,flags,scroll,speed,nap,trick,scale,outline,
                    s.pixels,s.info,sound?s.audio:null);
            main.post(()->{
                if(session!=s) { workers.execute(s::release); return; }
                busy=false;
                if(!visible) return;
                float[] f=s.info;
                if(f[7]==0 && f[10]>f[8] && f[11]>f[9]) {
                    int width=(int)f[2],height=(int)f[3];
                    if(bitmap==null || bitmap.getWidth()!=width || bitmap.getHeight()!=height)
                        bitmap=Bitmap.createBitmap(width,height,Bitmap.Config.ARGB_8888);
                    src.set((int)f[8],(int)f[9],(int)f[10],(int)f[11]);
                    anchorX=f[4]; anchorY=f[5]; raster=scale;
                    bitmap.setPixels(s.pixels,0,width,0,0,width,height);
                } else src.setEmpty();
                if(sound && count>0 && !away && prefs.getBoolean("sound",false)) voice.play(s.audio,count);
                if(stage!=null) {
                    if(reaction!=0 && motionEpoch==motionGeneration && motionVisible()) stage.reaction(reaction);
                    stage.present(f,scale);
                }
                invalidate();
                if(session!=s || (f[7]!=0 && away)) return;
                float fps=Math.max(2,Math.min(Math.max(30f,f[6]),prefs.getInt("max_fps",60)));
                main.removeCallbacks(drawNext);
                main.postDelayed(drawNext,Math.max(1,Math.round(1000f/fps)-(SystemClock.uptimeMillis()-now)));
            });
        });
    }
    @Override public boolean onTouchEvent(MotionEvent e) {
        if(stage!=null) return super.onTouchEvent(e);
        int a=e.getActionMasked();
        float size=Math.max(1,getWidth());
        aim((e.getX()-size/2)/size,(e.getY()-getHeight()*.72f)/size,
            a==MotionEvent.ACTION_DOWN,a==MotionEvent.ACTION_DOWN||a==MotionEvent.ACTION_MOVE,0);
        return true;
    }
    @Override protected void onDraw(Canvas c) {
        if(bitmap==null || src.isEmpty()) return;
        if(stage==null) {
            float unit=Math.min(getResources().getDisplayMetrics().density*prefs.getInt("size",96),
                Math.min(getWidth(),getHeight())*.60f);
            mapFrame(dest,getWidth()*.5f,getHeight()*.72f,unit/raster,
                bitmap.getWidth(),bitmap.getHeight(),anchorX,anchorY);
        }
        if(stage!=null) stage.background(c);
        c.drawBitmap(bitmap,null,dest,paint);
    }
}
