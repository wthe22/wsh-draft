
# Initialize Constants
colorList = (
    (0,0,0),
    (0,0,128),
    (0,128,0),
    (0,128,128),
    (128,0,0),
    (128,0,128),
    (128,128,0),
    (192,192,192),
    (128,128,128),
    (0,0,255),
    (0,255,0),
    (0,255,255),
    (255,0,0),
    (255,0,255),
    (255,255,0),
    (255,255,255)
)

def luminanace(color):
    col = list(color)
    for i in list(range(3)):
        col[i] /= 255
        if (col[i] <= 0.03928):
            col[i] /= 12.92
        else:
            col[i] = ((col[i] + 0.055) / 1.055) ** 2.4
    return (0.2126*col[0] + 0.7152*col[1] + 0.0722*col[2])

def contrast(lum1, lum2):
    val1 = (lum1 + 0.05) / (lum2 + 0.05)
    val2 = (lum2 + 0.05) / (lum1 + 0.05)
    if (val1 > val2):
        return val1
    return val2

# Initialize Arrays
luminanaceList = []
for color in colorList:
    luminanaceList.append(luminanace(color))

#Find all colors combination that passes
for i in list(range(16)):
    count = 0
    print("[%X] Luminance   %.3f" % (i,luminanaceList[i]))
    for j in list(range(16)):
        contrastValue = contrast(luminanaceList[i],luminanaceList[j])
        # print("[%X] %.3f" % (j,contrastValue))
        print("[%X] Contrast Ratio  %.3f" % (j,contrastValue))
        count += 1
    print("Count: %i" % (count))
    print()
input("Press enter to quit...")

'''
file = open("Contrast_List.txt", "w")
    file.write("\n%X_%X_L_%.3f" % (i,i,luminanaceList[i]))
        file.write(" %X%X_%X_R_%.3f" % (i,j,j,contrastValue))
file.close()
'''
