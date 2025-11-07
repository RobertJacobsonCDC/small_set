`smallvec`

```
SmallSet creation       time:   [10.958 ns 11.027 ns 11.109 ns]                              

HashSet creation        time:   [111.16 ns 112.58 ns 113.90 ns]                             

SmallSet insert         time:   [19.866 ns 19.936 ns 20.042 ns]                             

HashSet insert          time:   [26.835 ns 26.889 ns 26.953 ns]                            

SmallSet contains       time:   [596.26 ps 597.24 ps 598.36 ps]                              

HashSet contains        time:   [595.79 ps 596.33 ps 596.99 ps]                              

SmallMap creation       time:   [11.232 ns 11.284 ns 11.335 ns]                              

HashMap creation        time:   [98.058 ns 98.351 ns 98.649 ns]                             

SmallMap insert         time:   [20.546 ns 20.569 ns 20.594 ns]                             

HashMap insert          time:   [28.620 ns 28.661 ns 28.706 ns]                            

SmallMap get            time:   [4.4694 ns 4.4753 ns 4.4820 ns]                          

HashMap get             time:   [8.0426 ns 8.0697 ns 8.1094 ns] 
```

`main`

```
SmallSet creation       time:   [61.588 ns 61.790 ns 62.005 ns]

HashSet creation        time:   [111.28 ns 112.55 ns 113.83 ns]

SmallSet insert         time:   [19.383 ns 19.502 ns 19.699 ns]

HashSet insert          time:   [27.574 ns 27.641 ns 27.714 ns]

SmallSet contains       time:   [596.68 ps 597.75 ps 598.98 ps]

HashSet contains        time:   [597.38 ps 598.69 ps 600.21 ps]

SmallMap creation       time:   [69.983 ns 70.439 ns 70.920 ns]

HashMap creation        time:   [97.662 ns 98.010 ns 98.393 ns]

SmallMap insert         time:   [15.927 ns 15.958 ns 15.993 ns]

HashMap insert          time:   [26.814 ns 26.940 ns 27.088 ns]

SmallMap get            time:   [4.4768 ns 4.4841 ns 4.4921 ns]

HashMap get             time:   [6.2774 ns 6.2934 ns 6.3107 ns]

```

`smallvec_unrolled`

```
SmallSet creation       time:   [9.0724 ns 9.1897 ns 9.3446 ns]                              

HashSet creation        time:   [142.36 ns 143.20 ns 144.19 ns]                             

SmallSet insert         time:   [17.072 ns 17.110 ns 17.159 ns]                             

HashSet insert          time:   [53.997 ns 57.341 ns 60.749 ns]                           

SmallSet contains       time:   [596.82 ps 597.74 ps 598.80 ps]                              

HashSet contains        time:   [598.56 ps 600.29 ps 602.26 ps]                              

SmallMap creation       time:   [10.704 ns 10.732 ns 10.768 ns]                             

HashMap creation        time:   [162.51 ns 163.64 ns 164.67 ns]                             

SmallMap insert         time:   [17.852 ns 18.010 ns 18.203 ns]                             

HashMap insert          time:   [54.352 ns 57.699 ns 60.977 ns]                           

SmallMap get            time:   [2.5407 ns 2.6006 ns 2.6668 ns]                          

HashMap get             time:   [24.154 ns 24.392 ns 24.654 ns] 
```

`smallvec_unrolled_aggressive`

```
SmallSet creation       time:   [11.076 ns 11.168 ns 11.259 ns]                               

HashSet creation        time:   [144.07 ns 145.19 ns 146.34 ns]                             

SmallSet insert         time:   [11.931 ns 11.955 ns 11.982 ns]                             

HashSet insert          time:   [56.973 ns 59.374 ns 61.860 ns]                           

SmallSet contains       time:   [2.9755 ns 2.9782 ns 2.9813 ns]                               

HashSet contains        time:   [606.65 ps 613.87 ps 623.15 ps]                              

SmallMap creation       time:   [3.8041 ns 3.8896 ns 3.9833 ns]                               

HashMap creation        time:   [156.95 ns 157.31 ns 157.65 ns]                             

SmallMap insert         time:   [14.483 ns 14.507 ns 14.539 ns]                             

HashMap insert          time:   [54.896 ns 57.561 ns 60.142 ns]                           

SmallMap get            time:   [7.7491 ns 7.7584 ns 7.7692 ns]                          

HashMap get             time:   [24.229 ns 24.477 ns 24.779 ns] 
```

