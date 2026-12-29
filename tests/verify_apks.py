#!/usr/bin/env python3
"""Verify the packaged APKs independently of the Java simulation tests."""
import hashlib, json, pathlib, re, struct, subprocess, sys, zipfile
ROOT = pathlib.Path(__file__).resolve().parent.parent
EXPECTED = {"arm64-v8a": (2,183), "armeabi-v7a": (1,40), "x86": (1,3), "x86_64": (2,62)}

def tool(tool, *args):
    return subprocess.check_output([str(tool), *map(str,args)], text=True, stderr=subprocess.STDOUT)

def elf_check(blob, abi):
    cls, machine = EXPECTED[abi]
    assert blob[:4] == b'\x7fELF' and blob[4] == cls and blob[5] == 1, abi
    assert struct.unpack_from('<H',blob,18)[0] == machine, abi
    if cls == 2:
        phoff = struct.unpack_from('<Q',blob,32)[0]
        entsize, phnum = struct.unpack_from('<HH',blob,54)
        fmt = '<IIQQQQQQ'
    else:
        phoff = struct.unpack_from('<I',blob,28)[0]
        entsize, phnum = struct.unpack_from('<HH',blob,42)
        fmt = '<IIIIIIII'
    count=0
    for i in range(phnum):
        p=struct.unpack_from(fmt,blob,phoff+i*entsize)
        if p[0] != 1: continue # PT_LOAD
        count += 1
        offset, vaddr = (p[2],p[3]) if cls == 2 else (p[1],p[2])
        align=p[-1]
        assert align >= 16384 and (vaddr-offset)%16384 == 0, (abi,align,offset,vaddr)
    assert count > 0
    print(f'  {abi}: {count} load segments satisfy 16KiB alignment')

def verify(path, bt, follow):
    print(f'{path.name}: {path.stat().st_size} bytes SHA256 {hashlib.sha256(path.read_bytes()).hexdigest()}')
    badging=tool(bt/'aapt2','dump','badging',path)
    assert re.search(r"package: name='com\.wh0ba\.pitterpat_android' versionCode='10' versionName='0\.4\.5'",badging),badging[:500]
    assert "minSdkVersion:'26'" in badging and "targetSdkVersion:'35'" in badging
    perms=set(re.findall(r"uses-permission: name='([^']+)'",badging))
    expected={'RECEIVE_BOOT_COMPLETED','SYSTEM_ALERT_WINDOW','FOREGROUND_SERVICE','FOREGROUND_SERVICE_SPECIAL_USE','POST_NOTIFICATIONS','VIBRATE'}
    assert perms == {'android.permission.'+p for p in expected}, perms
    manifest=tool(bt/'aapt2','dump','xmltree',path,'--file','AndroidManifest.xml')
    assert ('com.wh0ba.pitterpat_android.FollowService' in manifest or '.FollowService' in manifest)==follow
    assert ('android.permission.BIND_ACCESSIBILITY_SERVICE' in manifest)==follow
    signer=tool(bt/'apksigner','verify','--verbose','--print-certs',path)
    assert re.search(r'Verified using v2.*: true',signer),signer
    assert re.search(r'Verified using v3 .*: true',signer),signer
    sha=re.search(r'certificate SHA-256 digest: ([0-9a-f]+)',signer).group(1)
    print('  signer SHA256',sha)
    tool(bt/'zipalign','-P','16','-c','4',path)
    with zipfile.ZipFile(path) as archive:
        assert archive.testzip() is None
        names=archive.namelist()
        assert len(names)==len(set(names)), 'duplicate entries'
        assert 'AndroidManifest.xml' in names and 'classes.dex' in names
        assert set(n for n in names if n.startswith('lib/') and n.endswith('.so')) == {f'lib/{abi}/libpitterpat.so' for abi in EXPECTED}
        for abi in EXPECTED: elf_check(archive.read(f'lib/{abi}/libpitterpat.so'),abi)
        assert 'assets/portraits/22.png' not in names, 'pig portrait present'
        catalog=json.loads(archive.read('assets/catalog.json'))
        # Accommodate the catalog container without losing strict checks on entries.
        species=catalog['species'] if 'species' in catalog else catalog['animals']
        assert len(species)==49
        assert set(s['index'] for s in species)==set(range(50))-{22}
        assert all(s['name'].lower() != 'pig' for s in species)
        assert sum(len(s['coats']) for s in species)==193
        assert sum(len(s['moves']) for s in species)==368
        assert all(f'assets/portraits/{s["index"]}.png' in names for s in species)
        assert ('res/xml/follow.xml' in names)==follow
        assert not any(re.search(r'\.(p12|jks|key|pem)$',n,re.I) for n in names), 'signing material in APK'
    print('  APK structure, catalog, package version, v2 signature and zip alignment verified')
    return sha
if __name__=='__main__':
    import os
    sdk=pathlib.Path(os.environ.get('ANDROID_HOME',os.environ.get('ANDROID_SDK_ROOT',ROOT/'toolchain')))
    bt=sdk/'build-tools'/os.environ.get('BUILD_TOOLS_VERSION','35.0.0')
    standard=verify(ROOT/'build/PitterPat.apk',bt,False)
    follow=verify(ROOT/'build/PitterPat-Follow.apk',bt,True)
    assert standard==follow,'editions signed by distinct keys'
    print('Both APKs use the same signing identity.')
