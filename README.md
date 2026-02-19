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

# License
This software is licensed under the GNU General Public License v3. The full license text can be found in the LICENSE file in this repository.

# Third-Party Licenses
This project uses third-party libraries that are governed by their respective licenses. For a complete list of these libraries, their licenses, and attributions, please refer to the THIRD_PARTY_LICENSES.txt file in this repository.
