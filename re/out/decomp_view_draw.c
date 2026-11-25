=== data/note_icons.png @ FUN_140050f20 140050f20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong * FUN_140050f20(longlong *param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  bool bVar6;
  double dVar7;
  undefined4 uVar8;
  int iVar9;
  int iVar10;
  undefined8 *puVar11;
  undefined8 *puVar12;
  undefined4 *puVar13;
  undefined8 *puVar14;
  int iVar15;
  int *piVar16;
  ulonglong uVar17;
  uint uVar18;
  int *piVar19;
  int iVar20;
  int iVar21;
  int iVar22;
  double dVar23;
  float fVar24;
  undefined1 auStack_1d8 [32];
  ulonglong local_1b8;
  longlong **local_1b0;
  int local_1a8;
  ulonglong local_1a0;
  uint local_198;
  int local_194;
  uint local_190;
  int local_18c;
  int local_188;
  int local_184;
  undefined8 local_180;
  undefined8 uStack_178;
  undefined8 local_170;
  undefined8 local_168;
  longlong local_160;
  longlong *local_150;
  undefined1 local_148 [32];
  longlong local_128;
  longlong *local_120;
  undefined **local_118;
  undefined8 *puStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 *puStack_e0;
  undefined8 *local_d8;
  undefined8 *puStack_d0;
  undefined8 *local_c8;
  undefined8 uStack_c0;
  int *local_b8;
  int *piStack_b0;
  int *local_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined8 uStack_88;
  longlong *local_80;
  undefined8 uStack_78;
  ulonglong local_70;
  
  local_70 = DAT_1403f19c0 ^ (ulonglong)auStack_1d8;
  iVar22 = 0;
  local_184 = (int)param_1[1] * *(int *)((longlong)param_1 + 0xc) + (int)param_1[3] * 2;
  local_118 = ChuniChartBitmapExporterContext::vftable;
  puStack_110 = (undefined8 *)0x0;
  local_108 = 0;
  uStack_100 = 0;
  local_f8 = 0;
  uStack_f0 = 0;
  local_e8 = 0;
  puStack_e0 = (undefined8 *)0x0;
  local_d8 = (undefined8 *)0x0;
  puStack_d0 = (undefined8 *)0x0;
  local_c8 = (undefined8 *)0x0;
  uStack_c0 = 0;
  local_150 = param_2;
  local_80 = param_2;
  FUN_140050d40(&local_118,
                *(int *)((longlong)param_1 + 0x14) +
                ((int)param_1[2] + *(int *)((longlong)param_1 + 0x14)) * 8);
  local_180 = 0;
  uStack_178 = 0;
  local_170 = 0;
  local_168 = 0;
  FUN_140003b50(&local_180,L"data/note_icons.png",0x13);
  puVar11 = (undefined8 *)FUN_14000ce10(local_148,param_1 + 9,&local_180);
  if (7 < (ulonglong)puVar11[3]) {
    puVar11 = (undefined8 *)*puVar11;
  }
  puVar12 = (undefined8 *)GdipAlloc(0x18);
  if (puVar12 == (undefined8 *)0x0) {
    puVar12 = (undefined8 *)0x0;
  }
  else {
    puVar12[1] = 0;
    puVar12[2] = 0;
    *puVar12 = Gdiplus::Bitmap::vftable;
    local_128 = 0;
    uVar8 = GdipCreateBitmapFromFile(puVar11,&local_128);
    *(undefined4 *)(puVar12 + 2) = uVar8;
    puVar12[1] = local_128;
  }
  puVar11 = puStack_e0;
  if (puStack_e0 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*puStack_e0;
    puStack_e0 = puVar12;
    (*(code *)*puVar14)(puVar11,1);
    puVar12 = puStack_e0;
  }
  puStack_e0 = puVar12;
  FUN_140002a40(local_148);
  FUN_140002a40(&local_180);
  local_128 = 0x3f80000000000000;
  local_1a0 = 0;
  puVar11 = (undefined8 *)GdipAlloc(0x18);
  if (puVar11 == (undefined8 *)0x0) {
    puVar11 = (undefined8 *)0x0;
  }
  else {
    puVar11[1] = 0;
    puVar11[2] = 6;
    *puVar11 = Gdiplus::LinearGradientBrush::vftable;
    local_120 = (longlong *)0x0;
    local_1b0 = &local_120;
    local_1b8 = local_1b8 & 0xffffffff00000000;
    uVar8 = GdipCreateLineBrush(&local_1a0,&local_128,0xff000000);
    *(undefined4 *)(puVar11 + 2) = uVar8;
    puVar11[1] = local_120;
  }
  puVar12 = local_d8;
  if (local_d8 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*local_d8;
    local_d8 = puVar11;
    (*(code *)*puVar14)(puVar12,1);
    puVar11 = local_d8;
  }
  local_d8 = puVar11;
  puVar11 = local_d8;
  local_80 = _DAT_140398930;
  uStack_78 = _UNK_140398938;
  puVar13 = (undefined4 *)thunk_FUN_1400f3188(0x10);
  iVar20 = 4;
  local_194 = 4;
  if (puVar13 == (undefined4 *)0x0) {
    *(undefined4 *)(puVar11 + 2) = 3;
  }
  else {
    *puVar13 = 0xaca54fd7;
    puVar13[1] = 0xac00ffff;
    puVar13[2] = 0xac00ffff;
    puVar13[3] = 0xacd64faf;
    iVar9 = GdipSetLinePresetBlend(puVar11[1],puVar13,&local_80,4);
    if (iVar9 != 0) {
      *(int *)(puVar11 + 2) = iVar9;
    }
    FUN_140004c40(puVar13);
  }
  local_128 = 0x3f80000000000000;
  local_1a0 = 0;
  puVar11 = (undefined8 *)GdipAlloc(0x18);
  if (puVar11 == (undefined8 *)0x0) {
    puVar11 = (undefined8 *)0x0;
  }
  else {
    puVar11[1] = 0;
    puVar11[2] = 6;
    *puVar11 = Gdiplus::LinearGradientBrush::vftable;
    local_120 = (longlong *)0x0;
    local_1b0 = &local_120;
    local_1b8 = local_1b8 & 0xffffffff00000000;
    uVar8 = GdipCreateLineBrush(&local_1a0,&local_128,0xff000000);
    *(undefined4 *)(puVar11 + 2) = uVar8;
    puVar11[1] = local_120;
  }
  puVar12 = puStack_d0;
  if (puStack_d0 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*puStack_d0;
    puStack_d0 = puVar11;
    (*(code *)*puVar14)(puVar12,1);
    puVar11 = puStack_d0;
  }
  puStack_d0 = puVar11;
  puVar11 = puStack_d0;
  local_80 = _DAT_140398930;
  uStack_78 = _UNK_140398938;
  puVar13 = (undefined4 *)thunk_FUN_1400f3188(0x10);
  if (puVar13 == (undefined4 *)0x0) {
    *(undefined4 *)(puVar11 + 2) = 3;
  }
  else {
    *puVar13 = 0xacd850ad;
    puVar13[1] = 0xacffe400;
    puVar13[2] = 0xacffe400;
    puVar13[3] = 0xaca64fd6;
    iVar9 = GdipSetLinePresetBlend(puVar11[1],puVar13,&local_80,4);
    if (iVar9 != 0) {
      *(int *)(puVar11 + 2) = iVar9;
    }
    FUN_140004c40(puVar13);
  }
  local_108 = CONCAT44(local_108._4_4_,*(undefined4 *)((longlong)param_1 + 0x14));
  uStack_88 = 0;
  local_90 = 0;
  uVar8 = GdipCreatePen1(0xff808080);
  uStack_88 = CONCAT44(uStack_88._4_4_,uVar8);
  uStack_98 = 0;
  local_a0 = 0;
  uVar8 = GdipCreatePen1(0xff404040);
  dVar7 = DAT_140398678;
  uStack_98 = CONCAT44(uStack_98._4_4_,uVar8);
  local_18c = *(int *)((longlong)param_1 + 0xc) * 0x780;
  fVar24 = (float)local_18c;
  local_188 = (int)((fVar24 / (float)(int)param_1[1]) * (float)*(int *)((longlong)param_1 + 0xc) *
                   (float)(int)param_1[3]);
  iVar10 = 0;
  local_120 = (longlong *)CONCAT44(local_120._4_4_,*(int *)(param_1[5] + 800));
  uVar18 = 0;
  local_1a0 = 0;
  local_80 = (longlong *)0x0;
  iVar9 = 4;
  local_1a8 = 4;
  iVar21 = 0;
  uVar17 = 0x780;
  local_198 = 0x780;
  local_b8 = (int *)0x0;
  piStack_b0 = (int *)0x0;
  local_a8 = (int *)0x0;
  local_160 = 0;
  local_128 = 0;
  iVar15 = *(int *)(param_1[5] + 800);
  do {
    local_190 = uVar18 & 0xff;
    if (iVar15 < iVar22) {
      local_190 = 1;
    }
    lVar3 = param_1[5];
    if (local_1a0 < (ulonglong)(*(longlong *)(lVar3 + 0x378) - *(longlong *)(lVar3 + 0x370) >> 4)) {
      lVar4 = *(longlong *)(*(longlong *)(lVar3 + 0x370) + local_128);
      if (*(int *)(lVar4 + 0x20) == iVar21) {
        iVar20 = *(int *)(lVar4 + 0x24);
        iVar9 = *(int *)(lVar4 + 0x28);
        uVar17 = (longlong)(iVar20 * 0x780) / (longlong)iVar9;
        local_198 = (uint)uVar17;
        uVar17 = uVar17 & 0xffffffff;
        local_1a0 = local_1a0 + 1;
        local_128 = local_128 + 0x10;
        local_1a8 = iVar9;
        local_194 = iVar20;
      }
    }
    bVar6 = false;
    if ((local_80 < (longlong *)(*(longlong *)(lVar3 + 0x3a8) - *(longlong *)(lVar3 + 0x3a0) >> 4))
       && (*(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x3a0) + local_160) + 0x20) == iVar21)) {
      bVar6 = true;
      local_80 = (longlong *)((longlong)local_80 + 1);
      local_160 = local_160 + 0x10;
    }
    if (((char)local_190 == '\0') && (((int)uVar17 - iVar10) + iVar22 <= local_18c)) {
      if (bVar6) goto LAB_140051440;
    }
    else {
LAB_140051440:
      local_f8 = CONCAT44(iVar22,iVar10);
      local_e8 = CONCAT44(local_e8._4_4_,iVar22 + local_188);
      uStack_f0 = CONCAT44(iVar10 - local_188,iVar22 - iVar10);
      iVar9 = (int)param_1[2];
      iVar20 = (int)local_108 + iVar9;
      local_108 = CONCAT44(iVar20,(int)local_108);
      if ((char)param_1[0xd] != '\0') {
        local_108 = CONCAT44(iVar9 + iVar20,iVar20);
        iVar20 = iVar9 + iVar20 + iVar9;
      }
      iVar9 = (int)param_1[3];
      iVar15 = (int)param_1[1] * *(int *)((longlong)param_1 + 0xc);
      iVar10 = (int)(((float)iVar15 -
                     ((float)(iVar22 - iVar10) / fVar24) * (float)(int)param_1[1] *
                     (float)*(int *)((longlong)param_1 + 0xc)) + (float)iVar9);
      if (iVar10 <= iVar9) {
        iVar10 = iVar9;
      }
      uStack_100 = CONCAT44(iVar10,iVar9 + iVar15);
      FUN_140050d40(&local_118,*(int *)((longlong)param_1 + 0x14) + iVar20,local_184);
      iVar20 = 0;
      do {
        puVar11 = puStack_110;
        iVar9 = ((int)(((int)param_1[2] >> 0x1f & 7U) + (int)param_1[2]) >> 3) * iVar20 +
                (int)local_108;
        local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,(int)uStack_100 + (int)param_1[3]);
        local_1b8 = CONCAT44(local_1b8._4_4_,iVar9);
        iVar9 = GdipDrawLineI(*puStack_110,local_a0,iVar9,uStack_100._4_4_ - (int)param_1[3]);
        puVar12 = puStack_110;
        if (iVar9 != 0) {
          *(int *)(puVar11 + 1) = iVar9;
        }
        iVar20 = iVar20 + 1;
      } while (iVar20 < 9);
      lVar3 = (longlong)piStack_b0 - (longlong)local_b8 >> 0x3f;
      if (((longlong)piStack_b0 - (longlong)local_b8) / 0x14 + lVar3 != lVar3) {
        local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,(int)uStack_100);
        local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
        iVar20 = GdipDrawLineI(*puStack_110,local_90,local_108 & 0xffffffff);
        if (iVar20 != 0) {
          *(int *)(puVar12 + 1) = iVar20;
        }
        (**(code **)*param_1)(param_1,&local_118,uStack_100 & 0xffffffff,local_b8[1]);
        piVar19 = piStack_b0;
        if (local_b8 != piStack_b0) {
          piVar16 = local_b8 + 2;
          do {
            iVar9 = piVar16[2];
            iVar10 = piVar16[-2];
            iVar20 = iVar10 + iVar9 / *piVar16;
            if (iVar20 < iVar10 + iVar9) {
              do {
                puVar11 = puStack_110;
                dVar23 = (double)(((float)iVar20 - (float)(int)local_f8) /
                                 ((float)iVar22 - (float)(int)local_f8));
                local_1b0 = (longlong **)
                            CONCAT44(local_1b0._4_4_,
                                     (int)((dVar7 - dVar23) * (double)(int)uStack_100 +
                                          (double)uStack_100._4_4_ * dVar23));
                local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
                iVar9 = GdipDrawLineI(*puStack_110,local_a0,local_108 & 0xffffffff);
                if (iVar9 != 0) {
                  *(int *)(puVar11 + 1) = iVar9;
                }
                iVar9 = piVar16[2];
                iVar20 = iVar20 + iVar9 / *piVar16;
                iVar10 = piVar16[-2];
              } while (iVar20 < iVar10 + iVar9);
            }
            puVar11 = puStack_110;
            dVar23 = (double)(((float)(iVar9 + iVar10) - (float)(int)local_f8) /
                             ((float)iVar22 - (float)(int)local_f8));
            iVar9 = (int)((dVar7 - dVar23) * (double)(int)uStack_100 +
                         (double)uStack_100._4_4_ * dVar23);
            local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,iVar9);
            local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
            iVar20 = GdipDrawLineI(*puStack_110,local_90,local_108 & 0xffffffff,iVar9);
            if (iVar20 != 0) {
              *(int *)(puVar11 + 1) = iVar20;
            }
            (**(code **)*param_1)(param_1,&local_118,iVar9,piVar16[-1] + 1);
            piVar1 = piVar16 + 3;
            piVar16 = piVar16 + 5;
          } while (piVar1 != piVar19);
        }
      }
      puVar11 = puStack_110;
      iVar20 = (int)param_1[2];
      local_1b0 = (longlong **)((ulonglong)local_1b0 & 0xffffffff00000000);
      if ((char)param_1[0xd] == '\0') {
        iVar9 = ((int)(iVar20 + (iVar20 >> 0x1f & 7U)) >> 3) - (int)local_108;
        iVar20 = (int)(iVar20 + (iVar20 >> 0x1f & 0xfU)) >> 4;
      }
      else {
        iVar9 = iVar20 * 2 - (int)local_108;
      }
      local_1b8 = CONCAT44(local_1b8._4_4_,
                           (int)uStack_100 + 1 + ((int)param_1[3] * 2 - uStack_100._4_4_));
      iVar20 = GdipSetClipRectI(*puStack_110,(int)local_108 - iVar20,
                                uStack_100._4_4_ - (int)param_1[3],local_108._4_4_ + 1 + iVar9);
      if (iVar20 != 0) {
        *(int *)(puVar11 + 1) = iVar20;
      }
      (**(code **)(*param_1 + 8))(param_1,&local_118);
      puVar11 = puStack_110;
      iVar20 = GdipResetClip(*puStack_110);
      if (iVar20 != 0) {
        *(int *)(puVar11 + 1) = iVar20;
      }
      iVar20 = *(int *)((longlong)param_1 + 0x14) + (int)param_1[2] + (int)local_108;
      if ((char)param_1[0xd] != '\0') {
        iVar20 = (int)param_1[2] + iVar20;
      }
      local_108 = CONCAT44(local_108._4_4_,iVar20);
      uVar17 = (ulonglong)local_198;
      iVar10 = iVar22;
      iVar9 = local_1a8;
      iVar20 = local_194;
      if (local_b8 != piStack_b0) {
        piStack_b0 = local_b8;
      }
    }
    uVar18 = local_190;
    local_180 = CONCAT44(iVar21,iVar22);
    uStack_178 = CONCAT44(iVar9,iVar20);
    iVar15 = (int)uVar17;
    local_170 = CONCAT44(local_170._4_4_,iVar15);
    if (piStack_b0 == local_a8) {
      FUN_140055fa0(&local_b8,piStack_b0,&local_180);
      iVar9 = local_1a8;
    }
    else {
      *piStack_b0 = iVar22;
      piStack_b0[1] = iVar21;
      piStack_b0[2] = iVar20;
      piStack_b0[3] = iVar9;
      piStack_b0[4] = iVar15;
      piStack_b0 = piStack_b0 + 5;
    }
    iVar21 = iVar21 + 1;
    iVar22 = iVar22 + iVar15;
    iVar15 = (int)local_120;
    if ((char)uVar18 != '\0') {
      if (local_b8 != (int *)0x0) {
        uVar17 = (((longlong)local_a8 - (longlong)local_b8) / 0x14) * 0x14;
        piVar19 = local_b8;
        if (0xfff < uVar17) {
          piVar19 = *(int **)(local_b8 + -2);
          if (0x1f < (ulonglong)((longlong)local_b8 + (-8 - (longlong)piVar19))) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34((longlong)local_a8 - (longlong)local_b8,uVar17 + 0x27);
          }
        }
        FUN_140004c40(piVar19);
      }
      puVar12 = (undefined8 *)FUN_1400f3188(0x28);
      puVar11 = (undefined8 *)0x0;
      if (puVar12 == (undefined8 *)0x0) {
        local_80 = (longlong *)0x0;
        puVar12 = puVar11;
      }
      else {
        *puVar12 = 0;
        puVar12[1] = 0;
        *(undefined4 *)(puVar12 + 1) = 1;
        *(undefined4 *)((longlong)puVar12 + 0xc) = 1;
        *puVar12 = std::_Ref_count_obj2<Gdiplus::Bitmap>::vftable;
        puVar12[2] = Gdiplus::Bitmap::vftable;
        local_80 = (longlong *)0x0;
        local_1b0 = &local_80;
        local_1b8 = 0;
        uVar8 = GdipCreateBitmapFromScan0(uStack_c0 & 0xffffffff,uStack_c0._4_4_,0,0x26200a);
        *(undefined4 *)(puVar12 + 4) = uVar8;
        puVar12[3] = local_80;
      }
      puVar14 = (undefined8 *)FUN_140056300(puVar12 + 2);
      if (local_c8 != (undefined8 *)0x0) {
        puVar11 = (undefined8 *)local_c8[1];
      }
      iVar22 = GdipDrawImageI(*puVar14,puVar11,0,0);
      if (iVar22 != 0) {
        *(int *)(puVar14 + 1) = iVar22;
      }
      if (puVar14 != (undefined8 *)0x0) {
        GdipDeleteGraphics(*puVar14);
        GdipFree(puVar14);
      }
      param_1[7] = (longlong)(puVar12 + 2);
      plVar5 = (longlong *)param_1[8];
      param_1[8] = (longlong)puVar12;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar5 + 1;
        lVar3 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar19 = (int *)((longlong)plVar5 + 0xc);
          iVar22 = *piVar19;
          *piVar19 = *piVar19 + -1;
          UNLOCK();
          if (iVar22 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      plVar5 = local_150;
      *local_150 = 0;
      local_150[1] = 0;
      if (param_1[8] != 0) {
        LOCK();
        piVar19 = (int *)(param_1[8] + 8);
        *piVar19 = *piVar19 + 1;
        UNLOCK();
      }
      *local_150 = param_1[7];
      local_150[1] = param_1[8];
      GdipDeletePen(local_a0);
      GdipDeletePen(local_90);
      local_118 = ChuniChartBitmapExporterContext::vftable;
      if (local_c8 != (undefined8 *)0x0) {
        (**(code **)*local_c8)(local_c8,1);
      }
      if (puStack_d0 != (undefined8 *)0x0) {
        (**(code **)*puStack_d0)(puStack_d0,1);
      }
      if (local_d8 != (undefined8 *)0x0) {
        (**(code **)*local_d8)(local_d8,1);
      }
      if (puStack_e0 != (undefined8 *)0x0) {
        (**(code **)*puStack_e0)(puStack_e0,1);
      }
      puVar11 = puStack_110;
      if (puStack_110 != (undefined8 *)0x0) {
        GdipDeleteGraphics(*puStack_110);
        GdipFree(puVar11);
      }
      return plVar5;
    }
  } while( true );
}


=== %03d @ FUN_140051b20 140051b20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140051b20(undefined8 param_1,longlong param_2,undefined8 param_3,int param_4)

{
  undefined8 *puVar1;
  uint uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  ushort uVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  undefined1 auStack_c8 [32];
  undefined4 local_a8;
  undefined4 local_a0;
  undefined4 local_98;
  float local_90;
  undefined4 local_88;
  undefined4 local_80;
  undefined4 local_78;
  undefined8 local_70;
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58;
  ulonglong local_50;
  
  local_50 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  param_4 = param_4 + 1;
  puVar8 = &local_58;
  if (param_4 < 1) {
    param_4 = 0;
  }
  FUN_140004260(&local_58,4,L"%03d",param_4);
  lstrlenW((LPCWSTR)&local_58);
  uVar4 = DAT_140398780;
  uVar3 = DAT_140398758;
  uVar5 = (ushort)local_58;
  do {
    if (uVar5 == 0) {
      return;
    }
    uVar2 = (uint)local_58 & 0xffff;
    switch(uVar2) {
    case 0x2e:
      iVar6 = 0x37;
      break;
    case 0x2f:
      iVar6 = 0x32;
      break;
    case 0x30:
    case 0x31:
    case 0x32:
    case 0x33:
    case 0x34:
    case 0x35:
    case 0x36:
    case 0x37:
    case 0x38:
    case 0x39:
      iVar6 = (uVar2 - 0x30) * 5;
      break;
    default:
      goto switchD_140051bec_default;
    }
    puVar1 = *(undefined8 **)(param_2 + 8);
    if (*(longlong *)(param_2 + 0x38) == 0) {
      uVar7 = 0;
    }
    else {
      uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
    }
    local_60 = 0;
    local_68 = 0;
    local_70 = 0;
    local_78 = 2;
    local_80 = uVar3;
    local_88 = uVar3;
    local_90 = (float)iVar6;
    local_98 = uVar4;
    local_a0 = uVar3;
    local_a8 = uVar3;
    iVar6 = GdipDrawImageRectRect(*puVar1,uVar7);
    if (iVar6 != 0) {
      *(int *)(puVar1 + 1) = iVar6;
    }
switchD_140051bec_default:
    uVar5 = *(ushort *)((longlong)puVar8 + 2);
    puVar8 = (undefined8 *)((longlong)puVar8 + 2);
    local_58 = (ulonglong)uVar5;
  } while( true );
}


=== Meiryo @ FUN_1400561c0 1400561c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400561c0(undefined8 *param_1,undefined8 param_2,undefined4 param_3)

{
  int iVar1;
  undefined4 uVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  undefined1 auStack_68 [32];
  undefined8 *local_48;
  undefined8 local_38;
  ulonglong local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  *param_1 = 0;
  local_30 = 0;
  local_38 = 0;
  iVar1 = GdipCreateFontFamilyFromName(L"Meiryo",0,&local_38);
  local_30 = local_30 & 0xffffffff00000000;
  *(int *)(param_1 + 1) = iVar1;
  uVar4 = local_38;
  if (iVar1 != 0) {
    puVar3 = DAT_140406a00;
    if (DAT_140406a00 == (undefined8 *)0x0) {
      DAT_140406a00 = &DAT_140406a08;
      uVar2 = GdipGetGenericFontFamilySansSerif(&DAT_140406a08);
      puVar3 = DAT_140406a00;
      *(undefined4 *)(DAT_140406a00 + 1) = uVar2;
    }
    uVar4 = *puVar3;
    iVar1 = *(int *)(puVar3 + 1);
    *(int *)(param_1 + 1) = iVar1;
    if (iVar1 != 0) goto LAB_1400562cc;
  }
  local_48 = param_1;
  iVar1 = GdipCreateFont(uVar4,param_3,0,3);
  *(int *)(param_1 + 1) = iVar1;
  if (iVar1 != 0) {
    puVar3 = DAT_140406a00;
    if (DAT_140406a00 == (undefined8 *)0x0) {
      DAT_140406a00 = &DAT_140406a08;
      uVar2 = GdipGetGenericFontFamilySansSerif(&DAT_140406a08);
      puVar3 = DAT_140406a00;
      *(undefined4 *)(DAT_140406a00 + 1) = uVar2;
    }
    iVar1 = *(int *)(puVar3 + 1);
    uVar4 = *puVar3;
    *(int *)(param_1 + 1) = iVar1;
    if (iVar1 == 0) {
      local_48 = param_1;
      uVar2 = GdipCreateFont(uVar4,param_3,0,3);
      *(undefined4 *)(param_1 + 1) = uVar2;
    }
  }
LAB_1400562cc:
  GdipDeleteFontFamily(local_38);
  return param_1;
}


