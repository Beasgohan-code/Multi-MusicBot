"""Real ffmpeg filter integration; opt in with QUOTE_TEST_FFMPEG=/path/to/ffmpeg.
This does not compile Rust or exercise the Rust quote renderer/Telegram transport.
"""
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import unittest
import zlib
R=Path(__file__).resolve().parents[1]

def fixture_png():
    def chunk(kind,data):
        return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data)&0xffffffff)
    rows=[]
    for y in range(512):
        row=bytearray(b'\0')
        for x in range(512):
            row.extend((240,240,240,255) if 40<x<460 and y%50<12 else (24,28,40,255))
        rows.append(row)
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',512,512,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(b''.join(rows)))+chunk(b'IEND',b'')

@unittest.skipUnless(os.environ.get('QUOTE_TEST_FFMPEG'),'requires explicitly selected real ffmpeg binary')
class QuoteEncoderIntegration(unittest.TestCase):
    def test_all_effects_encode_and_decode_as_bounded_vp9(self):
        binary=os.environ['QUOTE_TEST_FFMPEG']
        source=(R/'src/utils/quote_media.rs').read_text()
        filters=dict(re.findall(r'Effect::(\w+)=>"([^"\n]+)"',source))
        self.assertEqual(set(filters),{'Slide','Fade','Pop','Bounce'})
        with tempfile.TemporaryDirectory(prefix='quote-encode-test-') as tmp:
            image=Path(tmp)/'input.png';image.write_bytes(fixture_png())
            for name,vf in filters.items():
                with self.subTest(effect=name):
                    output=Path(tmp)/(name+'.webm')
                    result=subprocess.run([binary,'-nostdin','-hide_banner','-loglevel','error','-y','-threads','1','-filter_threads','1','-filter_complex_threads','1','-loop','1','-framerate','15','-i',str(image),'-t','2','-frames:v','30','-vf',vf,'-an','-c:v','libvpx-vp9','-b:v','160k','-crf','40','-threads','1','-pix_fmt','yuv420p','-fs','250000',str(output)],capture_output=True,timeout=15)
                    self.assertEqual(result.returncode,0,result.stderr.decode(errors='replace'))
                    self.assertLessEqual(output.stat().st_size,256*1024)
                    self.assertTrue(output.read_bytes().startswith(b'\x1aE\xdf\xa3'))
                    decoded=subprocess.run([binary,'-nostdin','-hide_banner','-threads','1','-i',str(output),'-f','null','-'],capture_output=True,timeout=15)
                    stderr=decoded.stderr.decode(errors='replace')
                    self.assertEqual(decoded.returncode,0,stderr)
                    self.assertIn('Video: vp9',stderr)
                    self.assertIn('512x512',stderr)
                    self.assertIn('00:00:02.00',stderr)
                    self.assertRegex(stderr,r'frame=\s*30\b')
                    self.assertNotIn('Audio:',stderr)
