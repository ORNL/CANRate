# CANRate

## Usage
```
Usage: canrate [OPTIONS] <INTERFACE> <DIRECTION>

Arguments:
  <INTERFACE>  
  <DIRECTION>  [possible values: tx, rx]

Options:
  -v, --verbose  Prints sent/received frames to STDOUT
  -w, --warn     Prints a warning if a frame fails to send or if a received frame does not contain the expected data
  -h, --help     Print help
  -V, --version  Print version
```

### Receiving
```
canrate --warn can0 rx
```

### Sending
```
canrate --warn can0 tx
```
