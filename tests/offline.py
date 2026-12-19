import os,pathlib,subprocess,sqlite3,json,tempfile
tmp=tempfile.TemporaryDirectory()
base=pathlib.Path(tmp.name)
os.environ['XDG_DATA_HOME']=str(base)
os.environ['PATH']=str(base)+':'+os.environ['PATH']
def stub(name,body):
 p=base/name
 p.write_text('#!/bin/sh\n'+body+'\n')
 p.chmod(0o700)
def nx(*args,ok=True):
 p=subprocess.run(['./bin/nexus',*args],capture_output=True,text=True)
 assert (p.returncode==0)==ok,(args,p.returncode,p.stderr)
 return p.stdout
stub('gdbus','echo actions')
stub('notify-send','printf "%s\\n" "$@" > "$XDG_DATA_HOME/notification"')
nx('--test-notification')
note=(base/'notification').read_text()
assert 'NEXUS · Test powiadomień' in note and 'default=Otwórz' in note
stub('notify-send','exit 1')
nx('--test-notification',ok=False)
print('Test sygnału i awarii powiadomień na atrapach usług: OK')
nx('--demo','--status')
nx('--status')
c=sqlite3.connect(base/'nexus/local.db')
mock=sqlite3.connect(base/'nexus-demo/local.db')
raw=mock.execute("SELECT v FROM kv WHERE k='data'").fetchone()[0]
c.execute("INSERT INTO kv VALUES('data',?)",(raw,))
c.commit()
stub('secret-tool','exit 1')
nx('--sync',ok=False)
def val(k):return c.execute('SELECT v FROM kv WHERE k=?',(k,)).fetchone()[0]
t1=int(val('retry'))
assert int(val('fail'))==1
nx('--timer')
assert int(val('fail'))==1
nx('--sync',ok=False)
assert int(val('fail'))==2 and int(val('retry'))-t1>=600
assert val('data')==raw
assert nx('--json','average')==nx('--demo','--json','average')
print('Błąd magazynu, odroczenie próby i zachowanie danych: OK')
stub('systemctl','exit 0')
os.environ['XDG_CONFIG_HOME']=str(base/'conf')
for i in [1,2,3,4,5,6,10,12,15,20,30,60,120]:
 nx('--install-timer',str(i))
 expr=(base/'conf/systemd/user/nexus.timer.d/interval.conf').read_text().split('OnCalendar=')[-1].strip()
 subprocess.run(['systemd-analyze','calendar',expr],check=True,capture_output=True)
print('13 harmonogramów: OK')
