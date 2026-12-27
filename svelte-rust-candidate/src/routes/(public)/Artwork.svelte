<script>
  let { kind = 'studio', mark = 'AS' } = $props();
</script>

<svg
  class="studio-artwork"
  viewBox="0 0 640 500"
  preserveAspectRatio="xMidYMid slice"
  aria-hidden="true"
  focusable="false"
>
  {#if kind === 'studio'}
    <rect width="640" height="500" fill="#c7cdb3" />
    <path d="M0 370 640 151v349H0z" fill="#a2ae94" />
    <path d="m-52 374 319-108 317 115-338 119H0z" fill="#b8c2a6" />
    <g transform="translate(326 287) rotate(17)">
      <rect x="-178" y="-150" width="340" height="282" fill="#858d76" />
      <rect x="-183" y="-159" width="340" height="282" fill="#2a382e" />
      <path d="M-162-135h294v231h-294z" fill="none" stroke="#bbc4a4" stroke-width="1.4" />
      <path d="M-155 82h137m-137 5h82" stroke="#bbc4a4" stroke-width="2" />
    </g>
    <g transform="translate(360 248) rotate(-13)">
      <rect x="-158" y="-174" width="302" height="353" fill="#858970" />
      <rect x="-162" y="-180" width="302" height="353" fill="#b9b7a1" />
      <rect x="-164" y="-185" width="302" height="353" fill="#e95838" />
      <path d="M-147-166h267v315h-267z" fill="none" stroke="#722d23" stroke-width="1.4" />
      <g fill="#662e26">
        <path
          d="M-141 92c37-22 64-53 78-89 15-37 22-75 52-104 12-11 32-20 52-22C12-95 7-62-5-19-20 34-52 72-98 92z"
        />
        <path
          d="M-104 119c52-24 88-66 108-115 19-46 26-85 69-112C52-77 55-52 51-26 44 28 24 77-34 119z"
        />
        <path d="M-22 119c39-24 66-66 75-115 6-35 6-59 19-80l1 57c0 63-13 104-45 138z" />
      </g>
      <path d="M-142-143h37m-37 6h22m140 269h64" stroke="#722d23" stroke-width="2" />
      <circle cx="103" cy="-139" r="7" fill="none" stroke="#722d23" stroke-width="1.8" />
    </g>
    <g transform="translate(180 340) rotate(-27)">
      <rect x="-97" y="-69" width="193" height="124" rx="1" fill="#919580" />
      <rect x="-101" y="-77" width="193" height="124" rx="1" fill="#f7efdb" />
      <path d="M-86-62H77v94H-86z" fill="none" stroke="#c1b9a5" />
      <text
        x="-73"
        y="10"
        fill="#252d26"
        font-family="Georgia,serif"
        font-size="74"
        font-style="italic"
        letter-spacing="-7"
      >
        {mark}
      </text>
      <path d="M38 11h24m-24 5h15" stroke="#444b3d" stroke-width="2" />
    </g>
    <g transform="translate(480 412) rotate(-13)">
      <rect x="-56" y="-8" width="135" height="20" rx="1" fill="#8a967e" />
      <rect x="-60" y="-12" width="134" height="18" rx="1" fill="#e6d379" />
      {#each [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] as tick}
        <path
          d={`M${-54 + tick * 10} -12v${tick % 3 === 0 ? 8 : 4}`}
          stroke="#6f653b"
          stroke-width="1.4"
        />
      {/each}
    </g>
  {:else if kind === 'book'}
    <rect width="640" height="500" fill="#a6bdcf" />
    <path d="m0 370 640-149v279H0z" fill="#90a7bb" />
    <g transform="translate(326 252) rotate(-12)">
      <path d="m-213-111 189-9 20 10 207-17 7 279-208 13-18-7-190 9z" fill="#677e90" />
      <path d="m-218-127 194-9 20 10 206-17 8 280-208 11-18-9-196 11z" fill="#d7d2c3" />
      <path d="m-219-134 196-6 19 10 207-17 5 278-206 11-18-10-197 12z" fill="#f5f0df" />
      <path d="m-23-140 19 10 6 272-18-10z" fill="#dad6c5" />
      <path d="m-197-109 149-4 3 168-149 6z" fill="#e26a4e" />
      <path d="m-172 49 99-146m-63 145 64-92" stroke="#843f34" stroke-width="14" />
      <path d="m18-101 166-12 6 146-166 12z" fill="#214955" />
      <path d="M26 31q32-108 71-103-23 33-24 88 40-77 90-94-23 21-39 70" fill="#9fbab2" />
      <text
        x="-191"
        y="103"
        fill="#2c302a"
        font-family="Georgia,serif"
        font-size="48"
        font-style="italic"
        letter-spacing="-3"
      >
        {mark}
      </text>
      <path d="m27 76 128-8m-127 18 107-7m-106 17 133-8" stroke="#797c6d" stroke-width="3" />
    </g>
  {:else if kind === 'pack'}
    <rect width="640" height="500" fill="#c8cd9f" />
    <path d="m0 355 640-119v264H0z" fill="#b6bc8d" />
    <g transform="translate(317 256) rotate(-7)">
      <path d="m-180 151 322-18 47 22-333 27z" fill="#939d77" />
      <path d="m-147-145 214-1 17 293-237 4z" fill="#db9e64" />
      <path d="m67-146 41 30 22 241-46 22z" fill="#b87d53" />
      <path d="m-147-145 47-19 208 48-41-30z" fill="#f0c591" />
      <path d="m-145-121 216 2" stroke="#98623c" stroke-width="3" stroke-dasharray="3 4" />
      <path d="m-155-84 228-2 10 175-236 4z" fill="#e9e4c2" />
      <path d="m73-86 39 21 13 139-42 15z" fill="#d0c9a5" />
      <text
        x="-126"
        y="-7"
        fill="#334b38"
        font-family="Georgia,serif"
        font-size="64"
        font-style="italic"
        letter-spacing="-4"
      >
        {mark}
      </text>
      <path d="M-121 37h65m-65 7h47" stroke="#676e50" stroke-width="2.4" />
      <path
        d="M-2 62q-2-56 33-91-5 28-33 91zm8-28q31-44 60-44-7 23-60 44zm-7 7q-35-6-48-37 35 1 48 37z"
        fill="#657e4a"
      />
      <g transform="translate(112 98) rotate(17)">
        <path d="M-43-30h96l8 94H-48z" fill="#322f29" />
        <path d="M-43-30h96l3 23h-99z" fill="#be6746" />
        <path d="M-33 3h77l2 47h-81z" fill="#ebe2b7" />
        <path d="M-21 27h49m-49 6H8" stroke="#526242" stroke-width="2" />
      </g>
    </g>
  {:else if kind === 'screen'}
    <rect width="640" height="500" fill="#e8b4a2" />
    <path d="m0 415 640-308v393H0z" fill="#d9a18f" />
    <g transform="translate(306 269) rotate(-9)">
      <rect x="-215" y="-125" width="394" height="272" rx="15" fill="#b17f70" />
      <rect x="-218" y="-137" width="394" height="272" rx="15" fill="#353b37" />
      <rect x="-205" y="-125" width="368" height="248" rx="6" fill="#f3ebdc" />
      <path d="M-187-97h334" stroke="#b8b1a3" stroke-width="2" />
      <circle cx="-184" cy="-110" r="4" fill="#bd4e36" /><circle
        cx="-171"
        cy="-110"
        r="4"
        fill="#9faea0"
      />
      <text
        x="-184"
        y="-36"
        fill="#29382e"
        font-family="Georgia,serif"
        font-size="54"
        font-style="italic"
        letter-spacing="-4"
      >
        {mark}
      </text>
      <path d="M-182-18h102m-102 10h78" stroke="#9f9d8d" stroke-width="3" />
      <rect x="-183" y="18" width="67" height="21" rx="10" fill="#2f4f43" />
      <path d="M-18-78h157V93H-18z" fill="#a7b6a4" />
      <path d="M-6 78q9-114 63-127-15 31-16 68 27-54 73-68-26 31-36 83z" fill="#365943" />
      <rect x="127" y="-32" width="108" height="200" rx="15" fill="#202e29" />
      <rect x="134" y="-23" width="94" height="181" rx="10" fill="#e5c36e" />
      <circle cx="181" cy="51" r="32" fill="#dc654a" />
      <path d="M150 104h61m-61 10h44m-44 10h55" stroke="#715d32" stroke-width="3" />
    </g>
  {:else}
    <rect width="640" height="500" fill="#d8ba72" />
    <path d="m0 347 640-187v340H0z" fill="#c5a361" />
    <g transform="translate(318 260) rotate(12)">
      <rect x="-151" y="-153" width="311" height="317" fill="#a18652" />
      <rect x="-157" y="-164" width="310" height="317" fill="#c46242" />
      <path d="M-137-142h269v273h-269z" fill="none" stroke="#773f31" stroke-width="1.5" />
      <path d="m-124 107 116-222 115 222h-47L-8-29l-67 136z" fill="#833e31" />
    </g>
    <g transform="translate(305 269) rotate(-12)">
      <rect x="-192" y="-81" width="300" height="169" fill="#a28855" />
      <rect x="-197" y="-91" width="300" height="169" fill="#f6eedc" />
      <path d="M-182-73H86V60h-268z" fill="none" stroke="#c3bba4" />
      <text
        x="-156"
        y="30"
        fill="#283f33"
        font-family="Georgia,serif"
        font-size="90"
        font-style="italic"
        letter-spacing="-8"
      >
        {mark}
      </text>
      <g transform="translate(48 4)" fill="#ce674b">
        <ellipse cy="-14" rx="9" ry="19" /><ellipse
          cy="-14"
          rx="9"
          ry="19"
          transform="rotate(60)"
        /><ellipse cy="-14" rx="9" ry="19" transform="rotate(120)" /><ellipse
          cy="-14"
          rx="9"
          ry="19"
          transform="rotate(180)"
        /><ellipse cy="-14" rx="9" ry="19" transform="rotate(240)" /><ellipse
          cy="-14"
          rx="9"
          ry="19"
          transform="rotate(300)"
        /><circle r="7" fill="#f6eedc" />
      </g>
    </g>
  {/if}
</svg>
