# externals/plugin-astro/other/script-typescript/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -6,10 +6,10 @@
   console.log(greeting, double(2));
 </script>
 
 <script src="./setup.ts">
-  const point = { x: 0, y: 0 } satisfies Record<string, number>;
-  console.log(point);
+	  const point = { x: 0, y: 0 } satisfies Record<string, number>
+	console.log(point)
 </script>
 
 <script type="module">
   const el = document.querySelector("#app");

`````

### Actual (oxfmt)

`````astro
<script>
  const greeting: string = "hello";
  function double(value: number): number {
    return value * 2;
  }
  console.log(greeting, double(2));
</script>

<script src="./setup.ts">
	  const point = { x: 0, y: 0 } satisfies Record<string, number>
	console.log(point)
</script>

<script type="module">
  const el = document.querySelector("#app");
  el.textContent = "hi";
</script>

<script is:inline>
  const total = 1 + 2;
  console.log(total);
</script>

`````

### Expected (prettier)

`````astro
<script>
  const greeting: string = "hello";
  function double(value: number): number {
    return value * 2;
  }
  console.log(greeting, double(2));
</script>

<script src="./setup.ts">
  const point = { x: 0, y: 0 } satisfies Record<string, number>;
  console.log(point);
</script>

<script type="module">
  const el = document.querySelector("#app");
  el.textContent = "hi";
</script>

<script is:inline>
  const total = 1 + 2;
  console.log(total);
</script>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -6,10 +6,10 @@
   console.log(greeting, double(2))
 </script>
 
 <script src="./setup.ts">
-  const point = { x: 0, y: 0 } satisfies Record<string, number>
-  console.log(point)
+	  const point = { x: 0, y: 0 } satisfies Record<string, number>
+	console.log(point)
 </script>
 
 <script type="module">
   const el = document.querySelector('#app')

`````

### Actual (oxfmt)

`````astro
<script>
  const greeting: string = 'hello'
  function double(value: number): number {
    return value * 2
  }
  console.log(greeting, double(2))
</script>

<script src="./setup.ts">
	  const point = { x: 0, y: 0 } satisfies Record<string, number>
	console.log(point)
</script>

<script type="module">
  const el = document.querySelector('#app')
  el.textContent = 'hi'
</script>

<script is:inline>
  const total = 1 + 2
  console.log(total)
</script>

`````

### Expected (prettier)

`````astro
<script>
  const greeting: string = 'hello'
  function double(value: number): number {
    return value * 2
  }
  console.log(greeting, double(2))
</script>

<script src="./setup.ts">
  const point = { x: 0, y: 0 } satisfies Record<string, number>
  console.log(point)
</script>

<script type="module">
  const el = document.querySelector('#app')
  el.textContent = 'hi'
</script>

<script is:inline>
  const total = 1 + 2
  console.log(total)
</script>

`````
