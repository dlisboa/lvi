# :filepath: show the file path

`:filepath`

Show the absolute path of the file of the current buffer on the message
line. A relative name starts from the working directory (see |:pwd|).
vibi removes `.` and `..` from the path, but it does not follow symbolic
links. A file that is not written yet also has a path.

A buffer with no file (for example after |:enew| or in a help window)
gives the error `E32: No file name`.

See also: |:pwd| |:ls|
