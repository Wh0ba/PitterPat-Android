package com.wh0ba.pitterpat_android;
import org.junit.*;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.annotation.Config;
import android.content.Intent;
import android.view.*;
import android.view.accessibility.*;
import org.robolectric.shadows.ShadowAccessibilityRecord;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.android.controller.ServiceController;
import org.robolectric.shadows.ShadowSettings;
@RunWith(RobolectricTestRunner.class)
@Config(sdk=35, manifest=Config.NONE)
public class Smoke {
 @Before public void legacyFullBodyModeForRegressionTests() {
  RuntimeEnvironment.getApplication().getSharedPreferences("pet",0)
      .edit().putBoolean(PetService.HEAD_ONLY,false).commit();
 }
 private Object field(Object o,String k) throws Exception {
  java.lang.reflect.Field f=o.getClass().getDeclaredField(k); f.setAccessible(true); return f.get(o);
 }
 private void frames(int count) throws Exception {
  for(int j=0;j<count;j++) {
    org.robolectric.shadows.ShadowLooper.idleMainLooper(60,java.util.concurrent.TimeUnit.MILLISECONDS);
    Thread.sleep(15);
  }
 }
 private void hold(View v){
  Assert.assertNotNull(v);
  Assert.assertNotNull(v.getParent());
  v.dispatchTouchEvent(MotionEvent.obtain(1,1,MotionEvent.ACTION_DOWN,5,5,0));
  org.robolectric.shadows.ShadowLooper.idleMainLooper(600,java.util.concurrent.TimeUnit.MILLISECONDS);
 }
 @Test public void sleepingParticlesKeepGroundFixed() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> c=Robolectric.buildService(PetService.class).create();
  long pet=Engine.create(0,0,0,43);
  try {
   PetService s=c.get();
   s.onStartCommand(new Intent("start"),0,1);
   frames(3);
   CatView cat=(CatView)field(s,"cat");
   System.out.println("Surface present "+(cat.getRootSurfaceControl()!=null));
   WindowManager.LayoutParams window=(WindowManager.LayoutParams)field(s,"params");
   int[] pixels=new int[180*170];
   float[] f=new float[12];
   int count=0, minTop=999, maxTop=0;
   android.graphics.Rect first=null;
   for(int i=0;i<600;i++) {
    Assert.assertTrue(Engine.frame(pet,1f/30,0,0,0,0,1,3,-1,72,0,pixels,f,null)>=0);
    if(f[6]!=12 || f[0]!=0 || f[1]!=0) continue;
    s.present(f,72);
    android.graphics.RectF dest=(android.graphics.RectF)field(cat,"dest");
    Assert.assertEquals((float)field(s,"y"),window.y+dest.top+f[5]*dest.height()/f[3],.001f);
    Assert.assertEquals((float)field(s,"x"),window.x+dest.left+f[4]*dest.width()/f[2],.001f);
    android.graphics.Rect bounds=new android.graphics.Rect(window.x,window.y,window.x+window.width,window.y+window.height);
    if(first==null) first=bounds;
    Assert.assertEquals(first,bounds);
    minTop=Math.min(minTop,(int)f[9]); maxTop=Math.max(maxTop,(int)f[9]); count++;
   }
   System.out.println("Nap frames "+count+", ink top "+minTop+" to "+maxTop);
   Assert.assertTrue(count>60 && maxTop-minTop>5);
  } finally { Engine.destroy(pet); c.destroy(); }
 }
 @Test public void launch(){
  try (ActivityController<MainActivity> a=Robolectric.buildActivity(MainActivity.class).setup()) {
   Assert.assertNotNull(a.get().findViewById(android.R.id.content));
  }
 }
 @Test public void service() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> c=Robolectric.buildService(PetService.class).create(); try {
   PetService s=c.get();
   s.onStartCommand(new Intent("start"),0,1);
   Assert.assertTrue(PetService.listening());
   float before=(float)field(s,"x");
   PetService.point(22,100);
   for(int j=0;j<100;j++){
     org.robolectric.shadows.ShadowLooper.idleMainLooper(20,java.util.concurrent.TimeUnit.MILLISECONDS);
     Thread.sleep(10);
   }
   Assert.assertNotNull(field(field(s,"cat"),"bitmap"));
   Assert.assertTrue((float)field(s,"x") < before);
   ServiceController<FollowService> ac = Robolectric.buildService(FollowService.class).create();
   try {
    AccessibilityEvent event = AccessibilityEvent.obtain(AccessibilityEvent.TYPE_VIEW_CLICKED);
    event.setPackageName("other.app");
    AccessibilityNodeInfo n = AccessibilityNodeInfo.obtain();
    n.setBoundsInScreen(new android.graphics.Rect(230,200,270,260));
    n.setVisibleToUser(true);
    ShadowAccessibilityRecord record = org.robolectric.shadow.api.Shadow.extract(event);
    record.setSourceNode(n);
    float target = (float)field(s,"tx");
    event.setPassword(true);
    ac.get().onAccessibilityEvent(event);
    Assert.assertEquals(target,(float)field(s,"tx"),0f);
    event.setPassword(false);
    ac.get().onAccessibilityEvent(event);
    Assert.assertTrue((float)field(s,"tx") > target);
   } finally { ac.destroy(); }
   View pet=(View)field(s,"cat");
   hold(pet);
   Assert.assertNotNull(field(s,"house"));
   Assert.assertNotNull(field(s,"table"));
   Assert.assertFalse((boolean)field(s,"hidden"));
   pet.dispatchTouchEvent(MotionEvent.obtain(1,610,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertTrue((boolean)field(s,"picnic"));
   float target=(float)field(s,"tx");
   PetService.point(300,300);
   Assert.assertEquals(target,(float)field(s,"tx"),0f);
   frames(8);
   org.robolectric.shadows.ShadowLooper.idleMainLooper(4000,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertEquals(0,(int)field(s,"bites"));
   int rest=(int)field(s,"restStep");
   org.robolectric.shadows.ShadowLooper.idleMainLooper(5500,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertNotEquals(rest,(int)field(s,"restStep"));
   Assert.assertTrue((boolean)field(s,"picnic"));
   pet.dispatchTouchEvent(MotionEvent.obtain(620,620,MotionEvent.ACTION_DOWN,5,5,0));
   pet.dispatchTouchEvent(MotionEvent.obtain(620,680,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertFalse((boolean)field(s,"picnic"));
   hold(pet);
   android.graphics.Rect r=(android.graphics.Rect)field(s,"houseBounds");
   java.lang.reflect.Method fling=PetService.class.getDeclaredMethod("thrownHome",float.class,float.class,float.class,float.class);
   fling.setAccessible(true);
   float doorX=r.exactCenterX(), startY=r.exactCenterY()+200;
   Assert.assertEquals(true,fling.invoke(s,doorX,startY,0f,-1800f));
   Assert.assertEquals(false,fling.invoke(s,doorX,startY,0f,1800f));
   Assert.assertEquals(false,fling.invoke(s,doorX,startY,0f,-120f));
   pet.dispatchTouchEvent(MotionEvent.obtain(1,612,MotionEvent.ACTION_MOVE,r.centerX(),r.centerY(),0));
   pet.dispatchTouchEvent(MotionEvent.obtain(1,630,MotionEvent.ACTION_UP,r.centerX(),r.centerY(),0));
   frames(10);
   Assert.assertTrue((boolean)field(s,"hidden"));
   Assert.assertNull(field(s,"table"));
   Assert.assertNull(field(s,"house"));
   android.app.Notification note=org.robolectric.Shadows.shadowOf(s.getSystemService(android.app.NotificationManager.class)).getNotification(10);
   Assert.assertEquals("Show",note.actions[0].title);
   Assert.assertTrue((note.flags & android.app.Notification.FLAG_ONGOING_EVENT)!=0);
   s.onStartCommand(org.robolectric.Shadows.shadowOf(note.actions[0].actionIntent).getSavedIntent(),0,2);
   frames(10);
   Assert.assertTrue(PetService.listening());
   Assert.assertFalse((boolean)field(s,"hidden"));
  }
  finally { c.destroy(); }
  Assert.assertFalse(PetService.isRunning());
 }



 @Test public void headOnlyInputWindowTracksAndPreservesGestures() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> ctrl=Robolectric.buildService(PetService.class).create();
  PetService service=ctrl.get();
  try {
   android.content.SharedPreferences prefs=service.getSharedPreferences("pet",0);
   prefs.edit().remove(PetService.HEAD_ONLY).putBoolean("paused",false)
     .putBoolean(Roam.ENABLED,true).putInt(Roam.SECONDS,5).commit();
   java.lang.reflect.Field opacity=PetService.class.getDeclaredField("maxObscuring");
   opacity.setAccessible(true); opacity.setFloat(service,.8f);
   service.onStartCommand(new Intent("start"),0,1);
   frames(12);
   View body=(View)field(service,"cat");
   View head=(View)field(service,"headTouch");
   WindowManager.LayoutParams bodyWindow=(WindowManager.LayoutParams)field(service,"params");
   WindowManager.LayoutParams headWindow=(WindowManager.LayoutParams)field(service,"headParams");
   Assert.assertNotNull("A separate head input window is attached",head);
   Assert.assertNotNull(head.getParent());
   Assert.assertTrue((bodyWindow.flags & WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE)!=0);
   Assert.assertEquals(0,headWindow.flags & WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE);
   Assert.assertTrue(1-(1-bodyWindow.alpha)*(1-headWindow.alpha)<=.8f);
   Assert.assertEquals("Use the highest safe opacity by default",.8f,bodyWindow.alpha,.003f);
   prefs.edit().putInt(OverlayOpacity.KEY,45).commit();
   Assert.assertEquals(.45f,bodyWindow.alpha,.0001f);
   prefs.edit().putInt(OverlayOpacity.KEY,100).commit();
   Assert.assertEquals(.8f,bodyWindow.alpha,.003f);
   Assert.assertEquals(1f,OverlayOpacity.effective(100,false,true,true,1),0);
   Assert.assertEquals(1f,OverlayOpacity.effective(100,true,false,false,.8f),0);
   float density=service.getResources().getDisplayMetrics().density;
   Assert.assertTrue(headWindow.width<=Math.round(42*density) && headWindow.height<=Math.round(42*density));
   Assert.assertTrue(headWindow.width<bodyWindow.width || headWindow.height<bodyWindow.height);
   long t=android.os.SystemClock.uptimeMillis();
   Assert.assertFalse("Body itself must not handle touch",body.dispatchTouchEvent(MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,5,5,0)));
   Assert.assertFalse((boolean)field(service,"held"));
   int originalX=headWindow.x, originalY=headWindow.y;
   PetService.point(25,100);
   frames(45);
   Assert.assertTrue("Head window follows real native movement",originalX!=headWindow.x || originalY!=headWindow.y);
   Assert.assertSame(head,field(service,"headTouch"));
   t=android.os.SystemClock.uptimeMillis();
   for(int i=0;i<2;i++) {
    head.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100,MotionEvent.ACTION_DOWN,5,5,0));
    head.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100+40,MotionEvent.ACTION_UP,5,5,0));
   }
   Roam roam=(Roam)field(service,"roam");
   Assert.assertTrue(roam.active());
   t+=300;
   head.dispatchTouchEvent(MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,5,5,0));
   Assert.assertFalse(roam.active());
   org.robolectric.shadows.ShadowLooper.idleMainLooper(600,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertNotNull(field(service,"table"));
   Assert.assertNotNull(field(service,"house"));
   Assert.assertNull("Furniture uses the pet's existing visual window",((View)field(service,"table")).getParent());
   Assert.assertNull(((View)field(service,"house")).getParent());
   frames(6);
   android.graphics.Rect tableBounds=(android.graphics.Rect)field(service,"tableBounds");
   android.graphics.Rect houseBounds=(android.graphics.Rect)field(service,"houseBounds");
   android.graphics.Rect visualBounds=new android.graphics.Rect(bodyWindow.x,bodyWindow.y,
       bodyWindow.x+bodyWindow.width,bodyWindow.y+bodyWindow.height);
   Assert.assertTrue(visualBounds.contains(tableBounds) && visualBounds.contains(houseBounds));
   Assert.assertEquals("Holding doesn't dim the pet",.8f,bodyWindow.alpha,.003f);
   head.dispatchTouchEvent(MotionEvent.obtain(t,t+610,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertTrue((boolean)field(service,"picnic"));
   frames(12);
   head=(View)field(service,"headTouch");
   Assert.assertNotNull("Head hotspot remains available at the picnic",head);
   t=android.os.SystemClock.uptimeMillis();
   head.dispatchTouchEvent(MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,5,5,0));
   head.dispatchTouchEvent(MotionEvent.obtain(t,t+40,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertFalse((boolean)field(service,"picnic"));
   service.onStartCommand(new Intent("hide"),0,2);
   Assert.assertNull(field(service,"headTouch"));
   service.onStartCommand(new Intent("show"),0,3);
   frames(12);
   Assert.assertNotNull(field(service,"headTouch"));
   prefs.edit().putBoolean(PetService.HEAD_ONLY,false).commit();
   frames(8);
   Assert.assertNull(field(service,"headTouch"));
   bodyWindow=(WindowManager.LayoutParams)field(service,"params");
   Assert.assertEquals(0,bodyWindow.flags & WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE);
   Assert.assertEquals(1f,bodyWindow.alpha,0);
  } finally { ctrl.destroy(); }
 }

 @Test public void doubleTapRoamsUntilTimeoutAndCancels() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> ctrl=Robolectric.buildService(PetService.class).create();
  PetService service=ctrl.get();
  try {
   android.content.SharedPreferences prefs=service.getSharedPreferences("pet",0);
   prefs.edit().putBoolean("paused",false).putBoolean(Roam.ENABLED,true).putInt(Roam.SECONDS,5).commit();
   service.onStartCommand(new Intent("start"),0,1);
   frames(6);
   View pet=(View)field(service,"cat");
   Roam roam=(Roam)field(service,"roam");
   long t=android.os.SystemClock.uptimeMillis();
   pet.dispatchTouchEvent(MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,5,5,0));
   pet.dispatchTouchEvent(MotionEvent.obtain(t,t+40,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertFalse(roam.active());
   pet.dispatchTouchEvent(MotionEvent.obtain(t+100,t+100,MotionEvent.ACTION_DOWN,5,5,0));
   pet.dispatchTouchEvent(MotionEvent.obtain(t+100,t+140,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertTrue(roam.active());
   Assert.assertFalse(PetService.listening());
   Assert.assertNull(field(service,"table"));
   Assert.assertNull(field(service,"cursor"));
   float firstX=(float)field(service,"tx"), firstY=(float)field(service,"ty");
   float beforeX=(float)field(service,"x"), beforeY=(float)field(service,"y");
   frames(45);
   Assert.assertTrue("Native pet should actually walk while roaming",
      Math.hypot((float)field(service,"x")-beforeX,(float)field(service,"y")-beforeY)>1);
   org.robolectric.shadows.ShadowLooper.idleMainLooper(5000,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertFalse(roam.active());
   Assert.assertFalse((boolean)field(service,"targeting"));
   t=android.os.SystemClock.uptimeMillis();
   for(int i=0;i<2;i++) {
    pet.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100,MotionEvent.ACTION_DOWN,5,5,0));
    pet.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100+40,MotionEvent.ACTION_UP,5,5,0));
   }
   Assert.assertTrue(roam.active());
   t+=300;
   pet.dispatchTouchEvent(MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,5,5,0));
   Assert.assertFalse(roam.active());
   pet.dispatchTouchEvent(MotionEvent.obtain(t,t+40,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertFalse(roam.active());
   prefs.edit().putBoolean(Roam.ENABLED,false).commit();
   t+=500;
   for(int i=0;i<2;i++) {
    pet.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100,MotionEvent.ACTION_DOWN,5,5,0));
    pet.dispatchTouchEvent(MotionEvent.obtain(t+i*100,t+i*100+40,MotionEvent.ACTION_UP,5,5,0));
   }
   Assert.assertFalse(roam.active());
  } finally { ctrl.destroy(); }
 }

 @Test public void stationaryHoldDelaysFurnitureUntilMovementStops() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> ctrl=Robolectric.buildService(PetService.class).create();
  PetService service=ctrl.get();
  try {
   service.getSharedPreferences("pet",0).edit().putBoolean("paused",false).commit();
   service.onStartCommand(new Intent("start"),0,1);
   frames(8);
   View pet=(View)field(service,"cat");
   pet.dispatchTouchEvent(MotionEvent.obtain(1,1,MotionEvent.ACTION_DOWN,5,5,0));
   for(int i=1;i<=4;i++) {
    org.robolectric.shadows.ShadowLooper.idleMainLooper(200,java.util.concurrent.TimeUnit.MILLISECONDS);
    pet.dispatchTouchEvent(MotionEvent.obtain(1,i*200+1,MotionEvent.ACTION_MOVE,5+i*36,5+i*20,0));
    Assert.assertNull("No furniture during continuous dragging",field(service,"table"));
   }
   org.robolectric.shadows.ShadowLooper.idleMainLooper(480,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertNull(field(service,"table"));
   Assert.assertNull(field(service,"house"));
   org.robolectric.shadows.ShadowLooper.idleMainLooper(25,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertNotNull(field(service,"table"));
   Assert.assertNotNull(field(service,"house"));
   pet.dispatchTouchEvent(MotionEvent.obtain(1,1400,MotionEvent.ACTION_MOVE,170,120,0));
   Assert.assertNotNull("Revealed targets stay available to receive the pet",field(service,"house"));
   pet.dispatchTouchEvent(MotionEvent.obtain(1,1500,MotionEvent.ACTION_CANCEL,170,120,0));
   Assert.assertNull(field(service,"table"));
   Assert.assertNull(field(service,"house"));
  } finally { ctrl.destroy(); }
 }
 @Test public void coatContrastAndNativeCrown() throws Exception {
  org.json.JSONArray animals=new org.json.JSONObject(Engine.catalog()).getJSONArray("species");
  int count=0;
  for(int i=0;i<animals.length();i++) {
   org.json.JSONObject entry=animals.getJSONObject(i);
   for(int c=0;c<entry.getJSONArray("coats").length();c++) {
    long palette=Engine.coatPalette(entry.getInt("index"),c);
    Assert.assertTrue(palette>=0);
    int base=0xff000000|(int)((palette>>>24)&0xffffff);
    Assert.assertTrue(AdhkarView.contrast(base,AdhkarView.opposite(base))>=4.5);
    count++;
   }
  }
  Assert.assertEquals(193,count);
  Assert.assertEquals(-1,Engine.coatPalette(22,0));
  long ginger=Engine.coatPalette(0,0), black=Engine.coatPalette(0,2);
  Assert.assertNotEquals(ginger,black);
  android.content.Context ctx=RuntimeEnvironment.getApplication();
  android.content.SharedPreferences p=ctx.getSharedPreferences("pet",0);
  p.edit().putInt("species",0).putInt("coat",0).commit();
  AdhkarView first=new AdhkarView(ctx,AdhkarView.PHRASES[0],22,500);
  p.edit().putInt("coat",2).commit();
  AdhkarView second=new AdhkarView(ctx,AdhkarView.PHRASES[0],22,500);
  Assert.assertNotEquals(first.coatColor,second.coatColor);
  Assert.assertEquals(0xff000000|(int)((ginger>>>24)&0xffffff),first.coatColor);
  Assert.assertTrue(AdhkarView.contrast(second.coatColor,second.textColor)>=4.5);
  long pet=Engine.create(0,0,0,43);
  try {
   int[] pixels=new int[600*564]; float[] f=new float[14];
   Assert.assertTrue(Engine.frame(pet,.03f,0,0,0,0,1,25,-1,96,0,pixels,f,null)>=0);
   Assert.assertTrue(Float.isFinite(f[12]) && Float.isFinite(f[13]));
   Assert.assertTrue(f[12]>=0 && f[12]<=f[2]);
   Assert.assertTrue(f[13]>=0 && f[13]<f[5]);
  } finally { Engine.destroy(pet); }
 }
 @Test public void furnitureResizesAndNotificationReturns() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> ctrl=Robolectric.buildService(PetService.class).create();
  PetService service=ctrl.get();
  android.content.SharedPreferences prefs=service.getSharedPreferences("pet",0);
  try {
   prefs.edit().remove(PicnicView.TABLE_SIZE).remove(PicnicView.HOUSE_SIZE)
       .putBoolean(PetService.KEEP_NOTIFICATION,true).putBoolean("paused",false).commit();
   service.onStartCommand(new Intent("start"),0,1);
   frames(8);
   View cat=(View)field(service,"cat");
   hold(cat);
   android.graphics.Rect table=(android.graphics.Rect)field(service,"tableBounds");
   android.graphics.Rect house=(android.graphics.Rect)field(service,"houseBounds");
   int originalTable=table.width(),originalHouse=house.width();
   Assert.assertTrue(originalTable>originalHouse);
   prefs.edit().putInt(PicnicView.TABLE_SIZE,40).putInt(PicnicView.HOUSE_SIZE,34).commit();
   Assert.assertTrue(table.width()<originalTable);
   Assert.assertTrue(house.width()<originalHouse);
   Assert.assertEquals(table.width(),((View)field(service,"table")).getLayoutParams().width);
   Assert.assertEquals(house.width(),((View)field(service,"house")).getLayoutParams().width);
   cat.dispatchTouchEvent(MotionEvent.obtain(1,620,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertTrue((boolean)field(service,"picnic"));
   prefs.edit().putInt(PicnicView.TABLE_SIZE,96).commit();
   frames(8);
   Assert.assertTrue((boolean)field(service,"picnic"));
   Assert.assertTrue(table.width()>originalTable);
   Assert.assertEquals(table.width(),((WindowManager.LayoutParams)field(service,"params")).width);
   service.onStartCommand(new Intent("hide"),0,2);
   var nm=service.getSystemService(android.app.NotificationManager.class);
   var shadow=org.robolectric.Shadows.shadowOf(nm);
   var note=shadow.getNotification(10);
   Assert.assertEquals("Show",note.actions[0].title);
   Assert.assertNotNull(note.deleteIntent);
   Intent dismissed=org.robolectric.Shadows.shadowOf(note.deleteIntent).getSavedIntent();
   Assert.assertEquals(PetService.ACTION_NOTIFICATION_DISMISSED,dismissed.getAction());
   nm.cancel(10);
   service.onStartCommand(dismissed,0,3);
   org.robolectric.shadows.ShadowLooper.idleMainLooper(500,java.util.concurrent.TimeUnit.MILLISECONDS);
   note=shadow.getNotification(10);
   Assert.assertNotNull(note);
   Assert.assertEquals("Show",note.actions[0].title);
   Assert.assertTrue((boolean)field(service,"hidden"));
   prefs.edit().putBoolean(PetService.KEEP_NOTIFICATION,false).commit();
   Assert.assertNull(shadow.getNotification(10).deleteIntent);
   nm.cancel(10);
   service.onStartCommand(dismissed,0,4);
   org.robolectric.shadows.ShadowLooper.idleMainLooper(500,java.util.concurrent.TimeUnit.MILLISECONDS);
   Assert.assertNull(shadow.getNotification(10));
  } finally { ctrl.destroy(); }
 }
 @Test public void motionLifecycleAndAxes() throws Exception {
  Assert.assertArrayEquals(new float[]{2,-3,4},MotionSensors.screenAxes(2,3,4,Surface.ROTATION_0),0);
  Assert.assertArrayEquals(new float[]{3,2,4},MotionSensors.screenAxes(2,3,4,Surface.ROTATION_90),0);
  Assert.assertArrayEquals(new float[]{-2,3,4},MotionSensors.screenAxes(2,3,4,Surface.ROTATION_180),0);
  Assert.assertArrayEquals(new float[]{-3,-2,4},MotionSensors.screenAxes(2,3,4,Surface.ROTATION_270),0);
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> controller=Robolectric.buildService(PetService.class);
  PetService s=controller.get();
  android.hardware.SensorManager manager=s.getSystemService(android.hardware.SensorManager.class);
  org.robolectric.Shadows.shadowOf(manager).addSensor(
      org.robolectric.shadows.ShadowSensor.newInstance(android.hardware.Sensor.TYPE_ACCELEROMETER));
  controller.create();
  android.content.SharedPreferences prefs=s.getSharedPreferences("pet",0);
  var kg=org.robolectric.Shadows.shadowOf(s.getSystemService(android.app.KeyguardManager.class));
  try {
   prefs.edit().putBoolean(MotionSensors.SHAKE,true).putBoolean(MotionSensors.GRAVITY,false)
       .putBoolean(MotionSensors.LOCKED_OFF,true).putBoolean("lockscreen",true).commit();
   s.onStartCommand(new Intent("start"),0,1);
   MotionSensors sensors=(MotionSensors)field(s,"motionSensors");
   frames(3); // The window may attach after addView returns.
   Assert.assertTrue(sensors.active());
   prefs.edit().putBoolean(MotionSensors.SHAKE,false).commit();
   Assert.assertFalse(sensors.active());
   prefs.edit().putBoolean(MotionSensors.GRAVITY,true).commit();
   Assert.assertTrue(sensors.active());
   android.content.BroadcastReceiver screen=(android.content.BroadcastReceiver)field(s,"screen");
   kg.setKeyguardLocked(true);
   screen.onReceive(s,new Intent(Intent.ACTION_SCREEN_ON));
   Assert.assertNotNull(field(s,"cat"));
   Assert.assertFalse(sensors.active());
   prefs.edit().putBoolean(MotionSensors.LOCKED_OFF,false).commit();
   frames(3);
   Assert.assertTrue(sensors.active());
   screen.onReceive(s,new Intent(Intent.ACTION_SCREEN_OFF));
   Assert.assertFalse(sensors.active());
   Assert.assertNull(field(s,"cat"));
   kg.setKeyguardLocked(false);
   screen.onReceive(s,new Intent(Intent.ACTION_USER_PRESENT));
   frames(3);
   Assert.assertTrue(sensors.active());
   s.onStartCommand(new Intent("hide"),0,2);
   Assert.assertFalse(sensors.active());
   s.onStartCommand(new Intent("show"),0,3);
   Assert.assertTrue(sensors.active());
   prefs.edit().putBoolean(MotionSensors.GRAVITY,false).putBoolean(MotionSensors.SHAKE,true).commit();
   View cat=(View)field(s,"cat");
   hold(cat);
   Assert.assertFalse(sensors.active());
   cat.dispatchTouchEvent(MotionEvent.obtain(1,610,MotionEvent.ACTION_UP,5,5,0));
   Assert.assertTrue((boolean)field(s,"picnic"));
   Assert.assertTrue(sensors.active());
   Assert.assertEquals(4,(int)field(s,"bites"));
   s.reaction(3); // same callback used by the native renderer after motion detection.
   Assert.assertEquals(0,(int)field(s,"bites"));
   Assert.assertEquals(4,(int)field(field(s,"table"),"dropped"));
   Assert.assertTrue((boolean)field(s,"picnic"));
  } finally { kg.setKeyguardLocked(false); controller.destroy(); }
 }
 @Test public void optionalAdhkarCaption() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> controller=Robolectric.buildService(PetService.class).create();
  PetService s=controller.get();
  android.content.SharedPreferences prefs=s.getSharedPreferences("pet",0);
  var kg=org.robolectric.Shadows.shadowOf(s.getSystemService(android.app.KeyguardManager.class));
  try {
   prefs.edit().remove(AdhkarView.ENABLED).putBoolean("lockscreen",true).commit();
   s.onStartCommand(new Intent("start"),0,1);
   frames(10);
   Assert.assertFalse((boolean)field(s,"adhkarScheduled"));
   Assert.assertArrayEquals(new String[]{"سبحان الله","الحمدلله","استغفر الله"},AdhkarView.PHRASES);
   AdhkarView small=new AdhkarView(s,AdhkarView.PHRASES[0],16,500);
   AdhkarView large=new AdhkarView(s,AdhkarView.PHRASES[0],36,500);
   Assert.assertTrue(((android.text.StaticLayout)field(large,"fill")).getPaint().getTextSize() >
       ((android.text.StaticLayout)field(small,"fill")).getPaint().getTextSize());
   Assert.assertEquals(-1,((android.text.StaticLayout)field(large,"fill")).getParagraphDirection(0));
   prefs.edit().putBoolean(AdhkarView.ENABLED,true).putInt(AdhkarView.INTERVAL,30).commit();
   Assert.assertTrue((boolean)field(s,"adhkarScheduled"));
   ((Runnable)field(s,"sayAdhkar")).run();
   AdhkarView caption=(AdhkarView)field(s,"adhkar");
   Assert.assertNotNull(caption);
   Assert.assertTrue(java.util.Arrays.asList(AdhkarView.PHRASES).contains(caption.phrase));
   WindowManager.LayoutParams p=(WindowManager.LayoutParams)field(s,"adhkarParams");
   Assert.assertTrue((p.flags & WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE)!=0);
   Assert.assertTrue((p.flags & WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE)!=0);
   Assert.assertTrue(p.x>=0 && p.x+p.width<=(int)field(s,"width"));
   Assert.assertTrue(p.y>=0 && p.y+p.height<=(int)field(s,"height"));
   Assert.assertTrue(p.y+p.height<=(float)field(s,"speechHeadY"));
   ((Runnable)field(s,"hideAdhkar")).run();
   Assert.assertNull(field(s,"adhkar"));
   ((Runnable)field(s,"sayAdhkar")).run();
   Assert.assertNotEquals(caption.phrase,((AdhkarView)field(s,"adhkar")).phrase);
   s.onStartCommand(new Intent("hide"),0,2);
   Assert.assertNull(field(s,"adhkar"));
   Assert.assertFalse((boolean)field(s,"adhkarScheduled"));
   s.onStartCommand(new Intent("show"),0,3);
   frames(6);
   Assert.assertTrue((boolean)field(s,"adhkarScheduled"));
   android.content.BroadcastReceiver screen=(android.content.BroadcastReceiver)field(s,"screen");
   kg.setKeyguardLocked(true);
   screen.onReceive(s,new Intent(Intent.ACTION_SCREEN_ON));
   Assert.assertFalse((boolean)field(s,"adhkarScheduled"));
   Assert.assertNull(field(s,"adhkar"));
   kg.setKeyguardLocked(false);
   screen.onReceive(s,new Intent(Intent.ACTION_USER_PRESENT));
   frames(6);
   Assert.assertTrue((boolean)field(s,"adhkarScheduled"));
   screen.onReceive(s,new Intent(Intent.ACTION_SCREEN_OFF));
   Assert.assertFalse((boolean)field(s,"adhkarScheduled"));
   Assert.assertNull(field(s,"adhkar"));
  } finally { kg.setKeyguardLocked(false); controller.destroy(); }
 }
 @Test public void lockDisplay() throws Exception {
  ShadowSettings.setCanDrawOverlays(true);
  ServiceController<PetService> c=Robolectric.buildService(PetService.class).create();
  PetService s=c.get();
  var kg=org.robolectric.Shadows.shadowOf(s.getSystemService(android.app.KeyguardManager.class));
  try {
   kg.setKeyguardLocked(true);
   android.content.BroadcastReceiver receiver=(android.content.BroadcastReceiver)field(s,"screen");
   receiver.onReceive(s,new Intent(Intent.ACTION_SCREEN_ON));
   s.onStartCommand(new Intent("start"),0,1);
   Assert.assertNull(field(s,"cat"));
   s.getSharedPreferences("pet",0).edit().putBoolean("lockscreen",true).commit();
   frames(5);
   Assert.assertNotNull(field(s,"cat"));
   Assert.assertFalse(PetService.listening());
   Assert.assertFalse(s.audible());
   Assert.assertTrue((((WindowManager.LayoutParams)field(s,"params")).flags & WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE)!=0);
   Assert.assertNotNull(LockPortrait.get(s));
   kg.setKeyguardLocked(false);
   receiver.onReceive(s,new Intent(Intent.ACTION_USER_PRESENT));
   Assert.assertTrue(PetService.listening());
   receiver.onReceive(s,new Intent(Intent.ACTION_SCREEN_OFF));
   Assert.assertNull(field(s,"cat"));
  } finally { kg.setKeyguardLocked(false); c.destroy(); }
 }
}
