# Input

`````astro
{/* prettier-ignore */}<pre>x</pre>
<p>{/* prettier-ignore */}<textarea>a</textarea></p>
{/* prettier-ignore */}
<div   a="1"  @click="f( )">x</div>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
{/* prettier-ignore */}
<pre>x</pre>
<p>
  {/* prettier-ignore */}
  <textarea>a</textarea>
</p>
{/* prettier-ignore */}
<div   a="1"  @click="f( )">x</div>

`````
