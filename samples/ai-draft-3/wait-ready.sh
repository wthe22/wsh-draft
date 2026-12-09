# Wait until a server answers, then run the end-to-end tests against it.
#
#   wsh wait-ready.sh
#   wsh wait-ready.sh http://localhost:3000/health --tries 20

# Wait for the server to answer, then run the tests.
fn main(
    url: str = "http://localhost:8080/health",       # the address to try
    tries: int = 10,                                 # how many times to try
    wait: int = 3,                                   # seconds between tries
) {
    set start = $(datetime)
    set n = 0
    loop {
        set n += 1
        if $(ok curl -fs $url >n) {      # ok: true when curl succeeds, false when it fails
            break
        }
        if $[$n >= $tries] {
            fail --code 2 $"{url} did not answer after {tries} tries"
        }
        echo $"Not ready, try {n} of {tries}; again in {wait}s" >e
        sleep $[$wait * 1000]            # sleep takes milliseconds
    }
    set took = $[$(datetime) - $start]
    echo $"Ready after {n} tries, {took.seconds}s"

    set env.BASE_URL = $url              # the tests read BASE_URL; every program run after this sees it
    npm run test:e2e
}

# wsh wait-ready.sh --tries 3
#   Not ready, try 1 of 3; again in 3s
#   Not ready, try 2 of 3; again in 3s
#   error: http://localhost:8080/health did not answer after 3 tries
