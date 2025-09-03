build:
  cargo build

release:
  cargo build --release

hidden:
  cargo run &

find:
  ps aux | grep "herpstat" | grep -v grep

kill:
  ps aux | grep "herpstat" | grep -v grep | awk '{print "kill -9 " $2}'

really-kill:
  ps aux | grep "herpstat" | grep -v grep | awk '{print "kill -9 " $2}' | sh
