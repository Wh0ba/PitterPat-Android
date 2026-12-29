package com.wh0ba.pitterpat_android;
import org.junit.*;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.annotation.Config;
import android.content.pm.*;
@RunWith(RobolectricTestRunner.class)
@Config(sdk=36, manifest=Config.NONE)
public class PackageCheck {
 @Test public void parse() {
  Assert.assertEquals(36,android.os.Build.VERSION.SDK_INT);
  PackageManager pm=RuntimeEnvironment.getApplication().getPackageManager();
  for(boolean follow:new boolean[]{false,true}) {
  String path=new java.io.File(follow?"../build/PitterPat-Follow.apk":"../build/PitterPat.apk").getAbsolutePath();
  PackageInfo p=pm.getPackageArchiveInfo(path,PackageManager.GET_SERVICES|PackageManager.GET_ACTIVITIES|PackageManager.GET_RECEIVERS|PackageManager.GET_PERMISSIONS);
  Assert.assertNotNull(p);
  Assert.assertEquals("com.wh0ba.pitterpat_android",p.packageName);
  Assert.assertEquals(follow?2:1,p.services.length);
  Assert.assertEquals(1,p.receivers.length);
  Assert.assertEquals(1,p.activities.length);
  Assert.assertEquals("0.4.5",p.versionName);
  Assert.assertEquals(10,p.versionCode);
  Assert.assertEquals(26,p.applicationInfo.minSdkVersion);
  Assert.assertEquals(35,p.applicationInfo.targetSdkVersion);
  java.util.Set<String> requested=new java.util.HashSet<>(java.util.Arrays.asList(p.requestedPermissions));
  for(String perm:new String[]{"SYSTEM_ALERT_WINDOW","FOREGROUND_SERVICE","FOREGROUND_SERVICE_SPECIAL_USE","POST_NOTIFICATIONS","RECEIVE_BOOT_COMPLETED","VIBRATE"})
   Assert.assertTrue("Expected permission "+perm,requested.contains("android.permission."+perm));
  for(String perm:new String[]{"REQUEST_INSTALL_PACKAGES","INTERNET","ACCESS_FINE_LOCATION","READ_EXTERNAL_STORAGE","WRITE_EXTERNAL_STORAGE"})
   Assert.assertFalse("Unexpected permission "+perm,requested.contains("android.permission."+perm));
  boolean hasAccessibility=false;
  for(ServiceInfo si:p.services) {
   if(si.name.endsWith(".FollowService")) {
    Assert.assertEquals("android.permission.BIND_ACCESSIBILITY_SERVICE",si.permission);
    hasAccessibility=true;
   } else {
    Assert.assertFalse(si.exported);
   }
  }
  Assert.assertEquals(follow,hasAccessibility);
  Assert.assertEquals(0,p.applicationInfo.flags & ApplicationInfo.FLAG_DEBUGGABLE);
  }
 }
}
