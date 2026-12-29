import subprocess, concurrent.futures as cf, xml.etree.ElementTree as ET, pathlib
def get(spec):
 g,a,v,e=spec
 base=('https://dl.google.com/dl/android/maven2/' if g.startswith('androidx') else 'https://repo.maven.apache.org/maven2/')+g.replace('.','/')+'/'+a+'/'+v+'/'+a+'-'+v+'.'
 out='lib/'+a+'.jar'
 if not pathlib.Path(out).exists():
  subprocess.run(['curl','--retry','2','-fsSL',base+e,'-o',out+e],check=True)
  if e=='aar':
   subprocess.run(['unzip','-p',out+e,'classes.jar'],stdout=open(out,'wb'),check=True)
  else: pathlib.Path(out+e).rename(out)
 if g!='org.robolectric':return []
 p=ET.fromstring(subprocess.check_output(['curl','--retry','2','-fsSL',base+'pom']))
 return [tuple(d.findtext('{*}'+k,'jar') for k in ('groupId','artifactId','version','type')) for d in p.findall('{*}dependencies/{*}dependency') if d.findtext('{*}scope')!='test']
seen=set()
todo={('org.robolectric',m,'4.16.1','jar') for m in 'robolectric annotations junit pluginapi resources sandbox utils utils-reflector plugins-maven-dependency-resolver shadows-framework nativeruntime'.split()}
todo.update({('org.ow2.asm','asm-tree','9.8','jar'),('org.ow2.asm','asm-util','9.8','jar'),('org.ow2.asm','asm-analysis','9.8','jar'),('org.hamcrest','hamcrest-core','1.3','jar'),('com.google.guava','failureaccess','1.0.2','jar')})
with cf.ThreadPoolExecutor(16) as pool:
 while todo:
  print(todo,flush=True); seen.update(todo)
  todo=set(sum(pool.map(get,todo),[]))-seen
