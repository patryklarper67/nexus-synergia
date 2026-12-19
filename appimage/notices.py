"""Collect the Debian license notices for the actual shared objects in the image."""
import os
import pathlib
import subprocess
import sys
import tarfile

base, prefix = map(pathlib.Path,sys.argv[1:])
docs = prefix / 'share/doc/nexus/debian'
docs.mkdir(parents=True, exist_ok=True)
wanted = {x.name for folder in ['lib','libexec'] for x in (prefix / folder).iterdir()}
chosen = set()
if 'DEB_DIR' in os.environ:
    for package in pathlib.Path(os.environ['DEB_DIR']).glob('*.deb'):
        # Match the sonames in the package file index without executing maintainer scripts.
        name = package.stem
        if not name.startswith(('lib','gdk','zlib')): continue
        if name.endswith(('-dev','-dbg','-data')):continue
        with subprocess.Popen(['dpkg-deb','--fsys-tarfile',package], stdout=subprocess.PIPE) as archive:
            with tarfile.open(fileobj=archive.stdout,mode='r|') as files:
                for entry in files:
                    if pathlib.PurePath(entry.name).name in wanted:
                        chosen.add(name)
                        wanted.discard(pathlib.PurePath(entry.name).name)
else:
    for name in sorted(wanted.copy()):
        p=subprocess.check_output(['dpkg-query','-S','*/'+name],text=True).splitlines()
        chosen.update(x.split(':')[0] for x in p)
        wanted.remove(name)
if wanted:
    raise RuntimeError('No package for '+str(wanted))
for name in sorted(chosen):
    (docs/name).write_bytes((base/'share/doc'/name/'copyright').read_bytes())
