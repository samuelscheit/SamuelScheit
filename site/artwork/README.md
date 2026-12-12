# Project artwork

The portfolio serves finished, transparent WebP illustrations. The renderer in this directory is optional. It creates the seven designs with Blender geometry, lighting, materials and typography.

On a Mac with Blender 5.2, run these commands from this directory. The numbers are pixel dimensions. Smaller previews use fewer samples.

```sh
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python covers.py -- 1080 native tenorm myro respond space
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python covers.py -- 810 pi birthday
```

The script uses the macOS supplemental fonts Georgia Bold, Arial Bold, Arial Black and Andale Mono. Each output is a transparent PNG named after the command argument and size. The shipped files use WebP quality 91. The corresponding slugs are nativeview, tenorm, myrodex, respond, spacebar, pi-harness and birthday-problem.

NativeView’s tile pattern follows the [original brand geometry](https://github.com/nativeview/nativeview/tree/main/docs/brand). The curves for the Myrodex badge and Respond icon come from the project artwork. Spacebar uses the [official logomark](https://github.com/spacebarchat/spacebarchat/tree/master/branding). The badge represents the project and has no access function.
