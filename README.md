# subnetcalculator
The program calculates ip ranges. Also it notices, whether the ip is: private, loopback, link-local, documented or multicast. 

Flags:
-i (--ip): IP address
-p (--prefix): prefix (default: 24) (optional)
--json: saves the output in a json file (ipconfig.json) (optional)

If the command runs without --json, the output is presented as a table in the terminal.
