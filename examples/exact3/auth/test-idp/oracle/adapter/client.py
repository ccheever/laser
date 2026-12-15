"""Run the K-backed CLI, including startup on an ephemeral loopback port."""
import re
import select
import subprocess
import sys

binary = sys.argv[1]
for args, reason in [
    (["--port"], "--port requires a value"),
    (["--port", "65536", "--bad"], "invalid --port"),
    (["--account"], "--account requires a value"),
    (["--account", "deny"], "configure a known fixture account"),
    (["--unknown", "--port"], "unknown fixture flag --unknown"),
]:
    reply = subprocess.run([binary, *args], capture_output=True, text=True, timeout=15)
    assert reply.returncode and reason in reply.stderr, reply
    print("cli passed")
with subprocess.Popen([binary, "--port", "0", "--account", "alice", "--expired-token"],
                      stdout=subprocess.PIPE, text=True) as child:
    try:
        assert select.select([child.stdout], [], [], 15)[0]
        assert re.fullmatch(r"http://127\.0\.0\.1:[1-9][0-9]*", child.stdout.readline().strip())
        print("cli passed")
    finally:
        child.terminate()
        child.wait(timeout=10)

# Exercise the same loopback requests through the original and K binaries.
# The deny account makes the redirect deterministic, including error fields.
import http.client
import urllib.parse
def compare_redirects(executable):
    with subprocess.Popen([executable,"--port","0","--account","alice"],
                          stdout=subprocess.PIPE, text=True) as proc:
        try:
            assert select.select([proc.stdout], [], [], 15)[0]
            issuer=proc.stdout.readline().strip()
            responses=[]
            for uri in ("http://127.0.0.1/C:/..","http://127.0.0.1/C|/..",
                        "http://127.0.0.1/C:/a/../..","notes://:@/cb",
                        "notes://@/cb","notes://h/cb","http://127.0.0.1/a/.."):
                args=dict(client_id="client",response_type="code",redirect_uri=uri,state="s",
                          code_challenge="E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
                          code_challenge_method="S256",account="deny")
                conn=http.client.HTTPConnection(urllib.parse.urlsplit(issuer).netloc,timeout=15)
                try:
                    conn.request("GET","/oauth/authorize?"+urllib.parse.urlencode(args))
                    response=conn.getresponse()
                    location=response.getheader("Location","").replace(urllib.parse.quote_plus(issuer),"ISSUER")
                    responses.append((response.status,location,response.read()))
                finally:
                    conn.close()
            return responses
        finally:
            proc.terminate()
            proc.wait(timeout=10)
if len(sys.argv)>2:
    original=compare_redirects(sys.argv[2])
    actual=compare_redirects(binary)
    assert actual==original,("redirect mismatch",original,actual)
    print("sockets",len(actual))
